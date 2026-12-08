// v5 door arithmetic from measured sizes (G\v4-z2: a full note's envelope 88,917 bytes; a pass note,
// one ~4,550-byte pass in the 32,768 bucket, envelope 45,225 bytes; a key 3,904 hex characters).
const MiB = 1 << 20, ENV = 88917, PASSENV = 45225, PASS = 4550, KEYHEX = 3904, NOTE_PAYLOAD = 53000;
const BUDGET = 256 * MiB, CAP = 4096;
console.log('1. The door byte budget (256 MiB a day per sender) against joins');
for (const [what, notes] of [['full join, 7-entry notes', 1429], ['full join, sixteen-parent entries', 1667]]) {
  const b = notes * ENV; console.log(`   ${what}: ${notes} notes x ${ENV} = ${(b / MiB).toFixed(1)} MiB; joins a day within the budget: ${(BUDGET / b).toFixed(2)}`);
}
const clerk = 14 * 64 * 45225, own = 64 * 45225 * 2; // 14 pages a day to 64 members; own change + carry to 64
console.log(`   a clerk's day (14 pages to 64 members, small notes): ${(clerk / MiB).toFixed(1)} MiB; with one full join: ${((clerk + 1429 * ENV) / MiB).toFixed(1)} MiB; with two: ${((clerk + 2 * 1429 * ENV) / MiB).toFixed(1)} MiB (over 256: refused door_budget for the rest of the day)`);
console.log('2. Withdrawals a switch-off spends (T15: 4,096 per key FOR LIFE, shared with ending friendships, which never expire)');
for (const n of [20, 64, 250]) {
  const one = n - 1, two = 2 * (n - 1);
  console.log(`   group of ${n}: whole group off = ${one} rows (${two} if a renewal is a new serial: the previous pass stays valid for its last 90 days); lifetime whole-group switch-offs ${Math.floor(CAP / one)} (or ${Math.floor(CAP / two)})`);
}
console.log('3. A lying introducer lists L keys (v5 D4: "one pass for each key listed"; no cap, no check)');
for (const L of [63, 500, 4096, 30000]) {
  const listMB = L * KEYHEX / 1e6, back = Math.ceil(L * PASS / NOTE_PAYLOAD), backMiB = back * ENV / MiB;
  console.log(`   L=${String(L).padStart(5)}: list ${listMB.toFixed(1)} MB in; newcomer signs ${L} passes and sends ${back} notes (${backMiB.toFixed(1)} MiB of ITS OWN door budget${backMiB > 256 ? ': over budget, its own changes refused today' : ''}); parked pass notes up to ${(L * PASSENV / MiB).toFixed(0)} MiB (no total cap); if every listed key is real: up to ${(L * 256 / 1024).toFixed(0)} GiB a day into the newcomer's mailbox for 180 days; whole-group off spends ${Math.min(L, CAP)} rows${L >= CAP ? ' = the whole lifetime allowance' : ''}`);
}
console.log('4. Removed members keep their door for up to 180 days (no withdrawal on removal)');
for (const K of [1, 10, 100, 3000]) console.log(`   K=${String(K).padStart(4)} removed accounts (an organiser's puppets; 3 life entries each): up to ${(K * 256 / 1024).toFixed(K < 4 ? 2 : 0)} GiB a day into members' mailboxes, about ${(K * 256 * 7 / 1024).toFixed(0)} GiB at rest at the 7-day expiry; members' phones download it all`);
