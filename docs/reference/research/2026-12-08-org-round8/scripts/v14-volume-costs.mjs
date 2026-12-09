// v14-volume-costs.mjs: what volumes cost (design v14, section 6 and 5.10). Deterministic: synthetic content from a
// seeded PRNG; summary sizes are real bytes from the house canonical CBOR encoder (web/shared/canonical-cbor.js).
// Inputs taken from v13 (each named where it is used): 7 entries a note and 1,429 notes in about 25 minutes for
// 10,000 entries (section 6, G\v4-z2), 121 to 141 MiB for those notes, 75 to 80 MB per 10,000-entry log on a
// phone, an ML-DSA-65 check 2.33 ms (section 2), 53,000 bytes of entries a frame (D6), the life cases (section 6).
// Run from the round-eight folder: node scripts/v14-volume-costs.mjs
import { cborText, cborBytes, cborMap, cborUint, cborArray } from '../../../../../web/shared/canonical-cbor.js';

function splitmix32(seed) { let s = seed >>> 0; return () => { s = (s + 0x9e3779b9) >>> 0; let z = s; z = Math.imul(z ^ (z >>> 16), 0x85ebca6b) >>> 0; z = Math.imul(z ^ (z >>> 13), 0xc2b2ae35) >>> 0; return ((z ^ (z >>> 16)) >>> 0) / 4294967296; }; }
const rnd = splitmix32(20261209);
const bytes = (n) => { const b = new Uint8Array(n); for (let i = 0; i < n; i++) b[i] = Math.floor(rnd() * 256); return b; };
const word = (n) => { let s = ''; for (let i = 0; i < n; i++) s += 'abcdefghijklmnopqrstuvwxyz '[Math.floor(rnd() * 27)]; return s; };
const m = (o) => cborMap(Object.entries(o).map(([k, v]) => [cborText(k), v]));

// ---- constants (proposed in v14; MAX_ENTRIES and RESERVE are v13's) ----
const MAX_ENTRIES = 10000, RESERVE = 512, VOLUME_FILL = 8192, STEP = 512;
console.log(`Constants: MAX_ENTRIES ${MAX_ENTRIES}, RESERVE ${RESERVE} (honest ceiling ${MAX_ENTRIES - RESERVE}), VOLUME_FILL ${VOLUME_FILL}, fallback step ${STEP}`);
console.log(`  no-book turn thresholds: owner ${VOLUME_FILL}, organiser ${VOLUME_FILL + STEP}, any member ${VOLUME_FILL + 2 * STEP}; all under the honest ceiling: ${VOLUME_FILL + 2 * STEP < MAX_ENTRIES - RESERVE}`);
console.log(`  room above the fill for the crossing page and the boundary: ${MAX_ENTRIES - RESERVE - VOLUME_FILL} entries`);

// ---- 1. the summary's size, real canonical CBOR ----
function summary({ N, roles, invites, open, standing, decided, losses, pending, names }) {
  const fps = Array.from({ length: N }, () => bytes(16)).sort((a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
  const bitmap = () => bytes(Math.ceil(N / 8));
  const choices = () => bytes(Math.ceil(N / 4)); // two bits a voter: none, yes, no, abstain
  const members = fps.map((fp, i) => m({ fp: cborBytes(fp), role: cborText(i === 0 ? 'owner' : i < 4 ? 'admin' : 'member'),
    ...(names ? { name: cborText(word(12)) } : {}), listing: cborUint(Math.floor(rnd() * 3)), joined_at: cborUint(1765000000000 + Math.floor(rnd() * 1e9)) }));
  const roleList = Array.from({ length: roles }, (_, i) => m({ id: cborText('role_' + i), name: cborText(word(10)), rank: cborUint(10 * i), perms: cborArray(['invite', 'remove', 'propose', 'assign'].slice(0, 1 + (i % 4)).map(cborText)) }));
  const q = (closes) => m({ id: cborBytes(bytes(32)), by: cborBytes(bytes(16)), opened_at: cborUint(1765000000000), motion: m({ kind: cborText('motion'), title: cborText(word(60)), body: cborText(word(400)), ...(closes ? { closes_at: cborUint(1766000000000) } : {}) }),
    electorate: cborBytes(bitmap()), extra: cborArray([]), choices: cborBytes(choices()) });
  const S = m({
    org: cborBytes(bytes(32)), volume: cborUint(3), prev_root: cborBytes(bytes(32)), finality: cborText('book'),
    settings: m({ name: cborText(word(24)), about: cborText(word(200)), directory: cborUint(1) }),
    roles: cborArray(roleList), members: cborArray(members),
    owner: cborBytes(fps[0]), keeper: cborBytes(fps[1]), dispute: cborArray([]), transfers: cborArray([]),
    invitations: cborArray(Array.from({ length: invites }, () => m({ id: cborBytes(bytes(32)), who: cborBytes(bytes(16)), role: cborText('member'), until: cborUint(1767000000000), by: cborBytes(bytes(16)), at: cborUint(1765000000000) }))),
    questions: cborArray([...Array.from({ length: open - standing }, () => q(true)), ...Array.from({ length: standing }, () => q(false))]),
    decided: cborArray(Array.from({ length: decided }, () => m({ id: cborBytes(bytes(32)), kind: cborText('motion'), title: cborText(word(60)), yes: cborUint(Math.floor(rnd() * N)), no: cborUint(Math.floor(rnd() * N)), abstain: cborUint(Math.floor(rnd() * 9)), page: cborBytes(bytes(32)) }))),
    losses: cborArray(Array.from({ length: losses }, () => m({ fp: cborBytes(bytes(16)), keeping: cborArray([cborBytes(bytes(32))]) }))),
    confirmed_through: m({ seq: cborUint(1200), page: cborBytes(bytes(32)) }),
    pending: cborArray(Array.from({ length: pending }, (_, i) => m({ seq: cborUint(1201 + i), page: cborBytes(bytes(32)), base_out: cborArray([]), base_in: cborArray([]), supporters: cborBytes(bitmap()) }))),
  });
  return S.length;
}
const scales = [
  { label: '64 members (case a)', N: 64, roles: 6, invites: 3, open: 5, standing: 2, decided: 60, losses: 16, pending: 30, names: true },
  { label: '250 members', N: 250, roles: 8, invites: 10, open: 8, standing: 3, decided: 60, losses: 64, pending: 30, names: true },
  { label: '2,500 members (village)', N: 2500, roles: 10, invites: 60, open: 20, standing: 8, decided: 10, losses: 625, pending: 30, names: true },
];
console.log('\n1. The summary, canonical CBOR bytes (names 12 characters, open questions with 400-character bodies, decided');
console.log('   questions of the volume, losses with one keeping entry each, 30 pages still waiting for confirmation):');
const FRAME_ENTRY_BYTES = 53000; // D6: about 53,000 bytes of entries in a frame
const sizes = {};
for (const s of scales) { const b = summary(s); sizes[s.N] = b; console.log(`   ${s.label.padEnd(26)} ${String(b).padStart(9)} bytes (${(b / 1024).toFixed(1)} KiB), ${(b / s.N).toFixed(0)} bytes a member, ${Math.ceil(b / FRAME_ENTRY_BYTES)} note(s)`); }
const s0 = summary({ ...scales[2], open: 0, standing: 0, decided: 0, losses: 0, pending: 0, invites: 0 });
console.log(`   2,500 members with nothing but the member list: ${s0} bytes, ${(s0 / 2500).toFixed(1)} bytes a member`);

// ---- 2. per-volume life, by v13's cases ----
const cases = [
  ['(a) book, 64, one change each a day, a result a day', 122, 138, 128],
  ['(b) book, 64, quiet, weekly results', 23, 33, 128],
  ['(c) book, 20, one change each a day', 48, 53, 40],
  ['(d) book, 20, three changes each a day', 88, 93, 40],
  ['(e) no book, 64, one change each a day, a close a day', 101, 115, 128],
  ['(a) plus one misbehaving member at RECORD_DAY 128', 250, 266, 128],
  ['village: book, 2,500, one change each a week, a weekly result', 728, 1085, 5000],
];
console.log(`\n2. Days per volume (a volume turns at ${VOLUME_FILL} entries; v13's per-day use, section 6; the first volume also holds`);
console.log('   the joinings, 2 per member, which later volumes do not repeat: members carry over in the summary):');
for (const [label, lo, hi, joins] of cases) {
  const later = [VOLUME_FILL / hi, VOLUME_FILL / lo], first = [Math.max(0, VOLUME_FILL - joins) / hi, Math.max(0, VOLUME_FILL - joins) / lo];
  const perYear = [365 / later[1], 365 / later[0]];
  console.log(`   ${label.padEnd(62)} ${lo}-${hi}/day: ${later[0].toFixed(0)}-${later[1].toFixed(0)} days (first volume ${first[0].toFixed(0)}-${first[1].toFixed(0)}); ${perYear[0].toFixed(1)}-${perYear[1].toFixed(1)} turns a year`);
}
console.log('   The group\'s life: unbounded (each turn starts a new volume); v13\'s single life was 68 to 77 days in case (a).');
console.log(`   Village per-day use: 357 changes + 14 pages + 357 to 714 carries (one or two per member per weekly result).`);

// ---- 3. joining from the newest volume ----
const NOTE_S = (25 * 60) / 1429, MIB_LO = 121 / 1429, MIB_HI = 141 / 1429, CHECK_MS = 2.33, PER_NOTE = 7;
const join = (entries, sumBytes) => { const notes = Math.ceil(entries / PER_NOTE) + Math.ceil(sumBytes / FRAME_ENTRY_BYTES); return { notes, min: notes * NOTE_S / 60, lo: notes * MIB_LO, hi: notes * MIB_HI, checks: (entries + 1) * CHECK_MS / 1000 }; };
console.log(`\n3. A newcomer's join: the founding, the newest turn, its summary, and the volume so far (v13's rates: ${NOTE_S.toFixed(2)} s a note,`);
console.log(`   ${(MIB_LO * 1024).toFixed(0)} to ${(MIB_HI * 1024).toFixed(0)} KiB a note, ${CHECK_MS} ms a signature check):`);
const pageLast = { 64: 6, 250: 20, 2500: 45 };
for (const s of scales) {
  const worstE = VOLUME_FILL + pageLast[s.N], avgE = Math.round(VOLUME_FILL / 2);
  const w = join(worstE, sizes[s.N]), a = join(avgE, sizes[s.N]);
  console.log(`   ${s.label.padEnd(26)} worst (just before a turn, ${worstE} entries): ${w.notes} notes, ${w.min.toFixed(1)} min, ${w.lo.toFixed(0)}-${w.hi.toFixed(0)} MiB, checks ${w.checks.toFixed(1)} s`);
  console.log(`   ${''.padEnd(26)} average (mid-volume, ${avgE} entries):         ${a.notes} notes, ${a.min.toFixed(1)} min, ${a.lo.toFixed(0)}-${a.hi.toFixed(0)} MiB, checks ${a.checks.toFixed(1)} s`);
}
const v13 = join(10000, 0);
console.log(`   v13 for comparison (a full 10,000-entry log, no summary): ${v13.notes} notes, ${v13.min.toFixed(1)} min, ${v13.lo.toFixed(0)}-${v13.hi.toFixed(0)} MiB, checks ${v13.checks.toFixed(1)} s`);
console.log('   (above 64 members the join also waits on X2\'s asking and on told seeds, as v13 section 6 says; village delivery is rung 8)');

// ---- 4. what a turn costs the members already in the group ----
console.log('\n4. A turn, for members already in the group: one page (book) or one turn entry (no book) to every member,');
console.log('   64 notes at 64 members (about a minute idle, as any change); each app computes the summary from what it holds');
console.log('   (no summary is ever sent to a member who holds the volume); the boundary entries no page recorded are signed');
console.log('   again in the new volume, votes automatically.');

// ---- 5. storage on each phone: old volumes are kept ----
const MB_LO = 75 / 10000, MB_HI = 80 / 10000;
console.log(`\n5. Old volumes kept on each phone (v13: 75 to 80 MB per 10,000 entries, so ${(VOLUME_FILL * MB_LO).toFixed(0)} to ${(VOLUME_FILL * MB_HI).toFixed(0)} MB a volume):`);
for (const [label, lo, hi] of cases) {
  const perYearVol = [365 * lo / VOLUME_FILL, 365 * hi / VOLUME_FILL];
  console.log(`   ${label.padEnd(62)} ${(perYearVol[0] * VOLUME_FILL * MB_LO).toFixed(0)}-${(perYearVol[1] * VOLUME_FILL * MB_HI).toFixed(0)} MB a year`);
}

// ---- 6. the no-book fallback ladder can never stall (and a red) ----
function ladder(thresholds, ceiling) { // the largest past any honest entry may reach is the ceiling; someone must be allowed to turn before it
  return thresholds.every((t) => t <= ceiling) ? `turn always possible (any member at ${thresholds[2]} <= ${ceiling})` : `STALLS: a threshold above the honest ceiling ${ceiling}`;
}
console.log('\n6. No group runs out of life (no book): with the owner and every organiser away, any member may turn once its own past');
console.log(`   holds ${VOLUME_FILL + 2 * STEP}; honest apps sign nothing whose past would pass ${MAX_ENTRIES - RESERVE}:`);
console.log(`   proposed ladder ${VOLUME_FILL}/${VOLUME_FILL + STEP}/${VOLUME_FILL + 2 * STEP}: ${ladder([VOLUME_FILL, VOLUME_FILL + STEP, VOLUME_FILL + 2 * STEP], MAX_ENTRIES - RESERVE)}`);
console.log(`   red, step 1,024 (8,192/9,216/10,240):     ${ladder([VOLUME_FILL, VOLUME_FILL + 1024, VOLUME_FILL + 2048], MAX_ENTRIES - RESERVE)}`);
