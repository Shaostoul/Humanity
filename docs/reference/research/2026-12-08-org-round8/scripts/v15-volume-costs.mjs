// v15-volume-costs.mjs: the summary's size with v15's fields, its parts, SUMMARY_MAX and its trimming, and the
// corrected join figures (design v15, V5, X2's parts line, section 6; the v14 delivery review, findings 2, 4 and 6).
// Deterministic: synthetic content from a seeded PRNG; sizes are real bytes from the house canonical CBOR encoder
// (web/shared/canonical-cbor.js). Inputs from v13 and v14, each named where it is used: 7 entries a note and 1,429
// notes in about 25 minutes for 10,000 entries (section 6), 121 to 141 MiB for those notes, up to 95 minutes from a
// busy inviter, 31 minutes and 3.2 hours with the inviter offline (G\v5-x2-offline), 53,000 characters a part (D6),
// D2's 256 MiB a day less D4's 64 MiB reserve (192 MiB a day of streaming from one inviter).
// Run from the round-eight folder: node scripts/v15-volume-costs.mjs
import { cborText, cborBytes, cborMap, cborUint, cborArray } from '../../../../../web/shared/canonical-cbor.js';

function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
const rnd = splitmix32(20261209);
const bytes = (n) => { const b = new Uint8Array(n); for (let i = 0; i < n; i++) b[i] = Math.floor(rnd() * 256); return b; };
const word = (n) => { let s = ''; for (let i = 0; i < n; i++) s += 'abcdefghijklmnopqrstuvwxyz '[Math.floor(rnd() * 27)]; return s; };
const m = (o) => cborMap(Object.entries(o).map(([k, v]) => [cborText(k), v]));
const KEY = 1952, PART_CHARS = 53000, MIB = 1048576;
const b64chars = (n) => 4 * Math.ceil(n / 3);
const parts = (n) => Math.ceil(b64chars(n) / PART_CHARS);
const kib = (n) => (n / 1024).toFixed(1) + ' KiB', mib = (n) => (n / MIB).toFixed(2) + ' MiB';

// ---- the summary's pieces (v15 fields) ----
const memberItem = (i, keys) => m({ ...(keys ? { key: cborBytes(bytes(KEY)) } : { fp: cborBytes(bytes(16)) }), role: cborText(i === 0 ? 'owner' : i < 4 ? 'organiser' : 'member'), name: cborText(word(12)), listing: cborUint(Math.floor(rnd() * 3)), joined_at: cborUint(1765000000000 + Math.floor(rnd() * 1e9)) });
const roleItem = (i) => m({ id: cborText('role_' + i), name: cborText(word(10)), rank: cborUint(10 * i), perms: cborArray(['invite', 'remove', 'propose', 'assign'].slice(0, 1 + (i % 4)).map(cborText)) });
const questionItem = (N, bodyChars, closes = true) => m({ id: cborBytes(bytes(32)), by: cborBytes(bytes(16)), opened_at: cborUint(1765000000000), motion: m({ kind: cborText('motion'), title: cborText(word(60)), body: cborText(word(bodyChars)), ...(closes ? { closes_at: cborUint(1766000000000) } : {}) }), electorate: cborBytes(bytes(Math.ceil(N / 8))), extra: cborArray([]), choices: cborBytes(bytes(Math.ceil(N / 4))) });
const inviteItem = () => m({ id: cborBytes(bytes(32)), who: cborBytes(bytes(16)), role: cborText('member'), until: cborUint(1767000000000), by: cborBytes(bytes(16)), at: cborUint(1765000000000) });
const decidedItem = (N) => m({ id: cborBytes(bytes(32)), kind: cborText('motion'), title: cborText(word(60)), yes: cborUint(Math.floor(rnd() * N)), no: cborUint(Math.floor(rnd() * N)), abstain: cborUint(Math.floor(rnd() * 9)), page: cborBytes(bytes(32)) });
const lossItem = (k) => m({ fp: cborBytes(bytes(16)), keeping: cborArray(Array.from({ length: k }, () => cborBytes(bytes(32)))) });
const pendingItem = (N, i) => m({ seq: cborUint(1201 + i), page: cborBytes(bytes(32)), base_out: cborArray([]), base_in: cborArray([]), supporters: cborBytes(bytes(Math.ceil(N / 8))) });
function summary({ N, keys = true, roles, invites, open, standing, body = 400, decided, losses, keeping = 1, pending, extraQuestions = [] }) {
  const S = m({
    org: cborBytes(bytes(32)), volume: cborUint(3), prev_root: cborBytes(bytes(32)), finality: cborText('book'),
    settings: m({ name: cborText(word(24)), about: cborText(word(200)), directory: cborUint(1) }),
    roles: cborArray(Array.from({ length: roles }, (_, i) => roleItem(i))), members: cborArray(Array.from({ length: N }, (_, i) => memberItem(i, keys))),
    owner: cborBytes(bytes(16)), keeper: cborBytes(bytes(16)), dispute: cborArray([]), transfers: cborArray([]),
    invitations: cborArray(Array.from({ length: invites }, inviteItem)),
    questions: cborArray([...Array.from({ length: open - standing }, () => questionItem(N, body, true)), ...Array.from({ length: standing }, () => questionItem(N, body, false)), ...extraQuestions]),
    decided: cborArray(Array.from({ length: decided }, () => decidedItem(N))),
    losses: cborArray(Array.from({ length: losses }, (_, i) => lossItem(typeof keeping === 'function' ? keeping(i) : keeping))),
    confirmed_through: m({ seq: cborUint(1200), page: cborBytes(bytes(32)) }),
    pending: cborArray(Array.from({ length: pending }, (_, i) => pendingItem(N, i))),
  });
  return S.length;
}

// ---- 1. honest sizes ----
const scales = [
  { label: '64 members (case a)', N: 64, roles: 6, invites: 3, open: 5, standing: 2, decided: 60, losses: 52, pending: 30 },
  { label: '250 members', N: 250, roles: 8, invites: 10, open: 8, standing: 3, decided: 60, losses: 200, pending: 30 },
  { label: '2,500 members (village)', N: 2500, roles: 10, invites: 60, open: 20, standing: 8, decided: 10, losses: 2000, pending: 30 },
];
const quarterTwo = (i) => (i % 4 === 0 ? 2 : 1);
console.log('1. The summary with v15\'s fields, canonical CBOR bytes; carried as base64 in parts of at most 53,000 characters.');
console.log('   Honest content: names 12 characters, open questions with 400-character bodies, decided questions of the volume,');
console.log('   about one loss a week carried from volume to volume (a year\'s worth: 52, 200, 2,000), a quarter with 2 keeping');
console.log('   entries, losses since undone included; 30 waiting pages. v14 (fingerprints, losses at the turn only) beside it:');
const honest = {};
for (const s of scales) {
  const v15 = summary({ ...s, keeping: quarterTwo }), v14 = summary({ ...s, keys: false, losses: Math.round(s.losses / 4) });
  honest[s.N] = v15;
  console.log(`   ${s.label.padEnd(26)} v15 ${String(v15).padStart(9)} bytes (${kib(v15)}), ${b64chars(v15)} characters, ${parts(v15)} part(s); v14 ${kib(v14)}, ${parts(v14)} part(s)`);
}
const membersOnly = (N) => summary({ N, roles: 0, invites: 0, open: 0, standing: 0, decided: 0, losses: 0, pending: 0 });
console.log(`   the member list alone (keys included): ${(membersOnly(64) / 64).toFixed(0)} bytes a member; ${kib(membersOnly(2500))} at 2,500 members`);

// ---- 2. what the caps allow, and SUMMARY_MAX ----
const atCaps = [
  ['4,096 losses (LOSSES_MAX), one keeping entry each', { losses: 4096, keeping: 1 }],
  ['4,096 losses, 16 keeping entries each', { losses: 4096, keeping: 16 }],
  ['1,000 standing questions of round seven\'s kind (never closing), 400-character bodies', { open: 1000, standing: 1000 }],
  ['100 standing questions with motions near OBJECT_MAX (47,000-character bodies)', { open: 100, standing: 100, body: 47000 }],
];
console.log('\n2. What v14\'s caps allow at 64 members without a ceiling (the rest as part 1):');
for (const [label, over] of atCaps) { const b = summary({ ...scales[0], keeping: 1, ...over }); console.log(`   ${label.padEnd(86)} ${mib(b).padStart(10)}, ${parts(b)} parts`); }
const NOTE_S = (25 * 60) / 1429, MIB_LO = 121 / 1429, MIB_HI = 141 / 1429, PER_NOTE = 7, CHECK_MS = 2.33;
const typicalJoin = Math.ceil((8192 + 6) / PER_NOTE);
console.log(`   SUMMARY_MAX candidates (parts at the ceiling; a typical join is ${typicalJoin} notes of entries):`);
for (const c of [1, 2, 4]) console.log(`     ${c} MiB: ${parts(c * MIB)} parts, ${(100 * parts(c * MIB) / typicalJoin).toFixed(1)}% more notes than a typical join; room for honest content above the 250-member summary: ${mib(c * MIB - honest[250])}`);
const SUMMARY_MAX = 2 * MIB;
console.log(`   chosen: SUMMARY_MAX ${SUMMARY_MAX / MIB} MiB (the design's reasons in V5). Untrimmable parts (members, roles, settings, owner, keeper,`);
console.log(`   transfers, decided, pending) are never trimmed, so a summary is at most max(SUMMARY_MAX, its untrimmable bytes):`);
for (const N of [64, 250, 1000, 2500]) { const u = summary({ N, roles: 8, invites: 0, open: 0, standing: 0, decided: 60, losses: 0, pending: 30 }); console.log(`     ${String(N).padStart(5)} members: untrimmable ${mib(u)} (${parts(u)} parts)${u > SUMMARY_MAX ? ': above SUMMARY_MAX, sent whole' : ''}`); }
const decidedCap = summary({ N: 64, roles: 0, invites: 0, open: 0, standing: 0, decided: 4744, losses: 0, pending: 1024 }) - membersOnly(64);
console.log(`   decided and pending are bounded by the volume: at most about 4,744 decisions (a question and a close each in 9,488`);
console.log(`   entries) and PENDING_MAX 1,024 waiting pages: ${mib(decidedCap)} at 64 members`);

// ---- 3. trimming at SUMMARY_MAX: one member's flood of standing questions ----
function itemsFor(N) {
  const items = [];
  // 20 honest askers, 2 questions each with 2,000-character bodies, asked in volume 2 (older); 3 honest invitations
  for (let a = 0; a < 20; a++) for (let q = 0; q < 2; q++) items.push({ kind: 'q', signer: 'h' + String(a).padStart(2, '0'), vol: 2, depth: 100 + a * 2 + q, bytes: questionItem(N, 2000, true).length, honest: true });
  for (let i = 0; i < 3; i++) items.push({ kind: 'inv', signer: 'h0' + i, vol: 3, depth: 50 + i, bytes: inviteItem().length, honest: true });
  // one member's 120 standing questions near OBJECT_MAX, asked in volume 3 (newer)
  for (let q = 0; q < 120; q++) items.push({ kind: 'q', signer: 'x99', vol: 3, depth: 200 + q, bytes: questionItem(N, 47000, false).length, honest: false });
  // losses: a year's worth, oldest first by their newest keeping entry
  for (let l = 0; l < 52; l++) items.push({ kind: 'loss', signer: '-', vol: 1 + Math.floor(l / 20), depth: l, bytes: lossItem(quarterTwo(l)).length, honest: true });
  return items;
}
const older = (a, b) => a.vol - b.vol || a.depth - b.depth;
function trim(items, base, rule) {
  let left = items.slice(), total = base + left.reduce((n, x) => n + x.bytes, 0);
  const carried = (x) => x.kind !== 'loss';
  while (total > SUMMARY_MAX) {
    let pick = null;
    const cs = left.filter(carried);
    if (cs.length) {
      if (rule === 'v15') {
        const by = new Map(); for (const x of cs) by.set(x.signer, (by.get(x.signer) || 0) + x.bytes);
        const top = [...by.entries()].sort((a, b) => b[1] - a[1] || (a[0] < b[0] ? -1 : 1))[0][0];
        pick = cs.filter((x) => x.signer === top).sort(older)[0];
      } else pick = cs.sort(older)[0]; // red: one global order, oldest first
    } else { const ls = left.filter((x) => x.kind === 'loss').sort(older); if (!ls.length) break; pick = ls[0]; }
    left = left.filter((x) => x !== pick); total -= pick.bytes;
  }
  return { left, total };
}
const N3 = 64, base3 = summary({ ...scales[0], invites: 0, open: 0, standing: 0, losses: 0 });
const items = itemsFor(N3), all3 = base3 + items.reduce((n, x) => n + x.bytes, 0);
console.log(`\n3. Trimming at SUMMARY_MAX (${SUMMARY_MAX / MIB} MiB), 64 members: 20 honest askers with 2 open questions each (volume 2), 3 open`);
console.log('   invitations, a year of losses, and one member\'s 120 standing questions of about 47 KB each (volume 3):');
console.log(`   red, no ceiling: the summary is ${mib(all3)}, ${parts(all3)} parts`);
for (const rule of ['v15', 'red']) {
  const { left, total } = trim(items, base3, rule);
  const kept = (pred) => left.filter(pred).length, had = (pred) => items.filter(pred).length;
  const label = rule === 'v15' ? 'v15 (the signer whose carried items take the most bytes, oldest first)' : 'red, one global order oldest first';
  console.log(`   ${label.padEnd(72)} ${mib(total)}, ${parts(total)} parts; honest questions kept ${kept((x) => x.kind === 'q' && x.honest)} of ${had((x) => x.kind === 'q' && x.honest)}, invitations ${kept((x) => x.kind === 'inv')} of ${had((x) => x.kind === 'inv')}, losses ${kept((x) => x.kind === 'loss')} of ${had((x) => x.kind === 'loss')}, the flooder's ${kept((x) => !x.honest)} of ${had((x) => !x.honest)}`);
}
const honestOnly = base3 + items.filter((x) => x.honest).reduce((n, x) => n + x.bytes, 0);
console.log(`   the same group without the flood: ${kib(honestOnly)}, ${parts(honestOnly)} parts, nothing trimmed (${honestOnly <= SUMMARY_MAX})`);

// ---- 4. the join, corrected ----
const BUSY_S = (95 * 60) / 1429, OFF6_S = (31 * 60) / 1429, OFF1_S = (3.2 * 3600) / 1429, DAY_MIB = 256 - 64;
const join = (entries, sumBytes) => { const notes = Math.ceil(entries / PER_NOTE) + parts(sumBytes); return { notes, lo: notes * MIB_LO, hi: notes * MIB_HI }; };
const row = (label, j, extra = '') => console.log(`   ${label.padEnd(64)} ${String(j.notes).padStart(5)} notes, ${j.lo.toFixed(0)}-${j.hi.toFixed(0)} MiB, ${(j.notes * NOTE_S / 60).toFixed(1)} min idle${extra}`);
console.log(`\n4. A newcomer's join from the newest turn at 64 members (the summary of part 1, ${parts(honest[64])} parts; v13's rates: ${NOTE_S.toFixed(2)} s a note idle,`);
console.log(`   ${BUSY_S.toFixed(2)} s busy, ${(MIB_LO * 1024).toFixed(0)}-${(MIB_HI * 1024).toFixed(0)} KiB a note; D2 less D4's reserve: ${DAY_MIB} MiB a day from one inviter):`);
const typ = join(8192 + 6, honest[64]);
row('typical: crossing page 6 entries over the fill (v14\'s "at most")', typ, `; busy inviter ${(typ.notes * BUSY_S / 60).toFixed(0)} min; checks ${((8198 + 1) * CHECK_MS / 1000).toFixed(1)} s`);
row('mid-volume (4,096 entries)', join(4096, honest[64]));
const outage = join(9488, honest[64]);
row('after a keeper outage: the crossing page holds 9,488 entries', outage, `; busy ${(outage.notes * BUSY_S / 60).toFixed(0)} min`);
const unrec = join(9488 + 64 * 128, honest[64]);
row('and every member\'s 128 unrecorded entries (S4b\') since the turn', unrec, `; ${unrec.hi > DAY_MIB ? 'above' : 'within'} ${DAY_MIB} MiB: ${Math.ceil(unrec.hi / DAY_MIB)} days from one inviter`);
console.log(`   inviter offline after the first answers (v13's G\\v5-x2-offline rates scaled to the typical join): ${(typ.notes * OFF6_S / 60).toFixed(0)} min with six answerers, ${(typ.notes * OFF1_S / 3600).toFixed(1)} hours with one`);
const vol = join(8192, 0), years2 = 12;
console.log(`   "Check the whole history", and Q8's whole-history alternative: about ${vol.notes} notes and ${vol.lo.toFixed(0)}-${vol.hi.toFixed(0)} MiB per earlier volume; two years of case (a)`);
console.log(`   (${years2} volumes): ${(years2 * vol.notes * NOTE_S / 3600).toFixed(1)} hours of sending and ${(years2 * vol.hi / 1024).toFixed(2)} GiB, which D2's allowance spreads over ${(years2 * vol.lo / DAY_MIB).toFixed(1)} to ${(years2 * vol.hi / DAY_MIB).toFixed(1)} days from one inviter`);
const sumOnlyKeys = parts(honest[64]) - parts(summary({ ...scales[0], keys: false, losses: 13 }));
console.log(`   the summary's keys add about ${sumOnlyKeys} parts to a join at 64 members`);
