// v16-summary-limit.mjs: can a newcomer assemble every summary an honest writer must send? (design v16, X2's receiver
// limit, the turn's summary_len, MEMBER_CAP, V5; the v15 delivery review, item 4 of its v14 check, whose
// orgdel15-summary-cap.mjs this extends). The summary pieces are v15-volume-costs.mjs lines 1-44, unchanged: real bytes
// from the house canonical CBOR encoder (web/shared/canonical-cbor.js), synthetic content from a seeded PRNG.
// Run from the round-eight folder: node scripts/v16-summary-limit.mjs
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


// ---- v16: X2's receiver limit and the first build's member cap ----
// v15 (red): X2 "assembles one Σ at a time per organisation (at most `SUMMARY_MAX` and one part)", below what V5's
//   untrimmable parts allow (members, roles, settings, owner, keeper, dispute, transfers, decided and pending).
// v16: T states Σ's byte length (`summary_len`, signed beside its hash); a receiver refuses a T whose `summary_len`
//   passes SUMMARY_LIMIT, 8 MiB, and assembles at most `summary_len` bytes; the fold applies no acceptance while the
//   group holds MEMBER_CAP members (an honest app signs none), so V5's untrimmable bound stays under SUMMARY_LIMIT at
//   every size the group can reach. MEMBER_CAP is the largest member count whose untrimmable Σ, with a full volume of
//   decisions and PENDING_MAX waiting pages, fits SUMMARY_LIMIT, rounded down to a hundred.
const SUMMARY_MAX = 2 * MIB, V15_CAP = SUMMARY_MAX + Math.floor(PART_CHARS * 3 / 4), SUMMARY_LIMIT = 8 * MIB;
const untrim = (N, decided, pending) => summary({ N, roles: 8, invites: 0, open: 0, standing: 0, decided, losses: 0, pending });
const full = (N) => untrim(N, 4744, 1024), honest = (N) => untrim(N, 60, 30);
let lo = 1, hi = 6000; while (lo < hi) { const mid = (lo + hi + 1) >> 1; if (full(mid) <= SUMMARY_LIMIT) lo = mid; else hi = mid - 1; }
const MEMBER_CAP = Math.floor(lo / 100) * 100;
console.log(`V15's receiver cap: ${V15_CAP} bytes. v16: SUMMARY_LIMIT ${SUMMARY_LIMIT} bytes (8 MiB); the full-volume untrimmable summary fits it up to ${lo} members, so MEMBER_CAP ${MEMBER_CAP}.`);
let reds = 0, greens = 0, controls = 0;
for (const N of [64, 250, 564, 1050, 2500, MEMBER_CAP]) {
  for (const [label, f] of [['honest volume', honest], ['full volume', full]]) {
    const size = f(N); const v15 = size <= V15_CAP; const v16 = size <= SUMMARY_LIMIT;
    console.log(`  ${String(N).padStart(4)} members, ${label.padEnd(13)}: the untrimmable summary ${mib(size)} (${parts(size)} parts); v15 receiver ${v15 ? 'assembles it' : 'REFUSES it: no newcomer can start from this turn'}; v16 receiver ${v16 ? 'assembles it' : 'refuses it'}`);
    if (N === 64) { if (v15 && v16) controls++; } else { if (!v15) reds++; if (v16) greens++; }
  }
}
console.log(`  past MEMBER_CAP: the fold applies no acceptance, so no group reaches ${MEMBER_CAP + 1} members; a writer whose turn states a larger summary_len is refused before any part is fetched`);
console.log(`\nSummary: at 64 members both receivers assemble (${controls} of 2 controls); v15's receiver refuses a summary an honest writer must send in ${reds} of 10 larger cases; v16's assembles it in ${greens} of 10. Join cost of the largest summary at MEMBER_CAP: ${parts(full(MEMBER_CAP))} parts of 53,000 characters, beside the join's 1,176 notes.`);
