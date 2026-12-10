// v15-volume-costs.mjs: the summary's size with v15's fields, its parts, SUMMARY_MAX and its trimming, and the
// corrected join figures (design v15, V5, X2's parts line, section 6; the v14 delivery review, findings 2, 4 and 6).
// Deterministic: synthetic content from a seeded PRNG; sizes are real bytes from the house canonical CBOR encoder
// (web/shared/canonical-cbor.js). Inputs from v13 and v14, each named where it is used: 7 entries a note and 1,429
// notes in about 25 minutes for 10,000 entries (section 6), 121 to 141 MiB for those notes, up to 95 minutes from a
// busy inviter, 31 minutes and 3.2 hours with the inviter offline (G\v5-x2-offline), 53,000 characters a part (D6),
// D2's 256 MiB a day less D4's 64 MiB reserve (192 MiB a day of streaming from one inviter).
// Run from the round-eight folder: node scripts/v15-volume-costs.mjs
import { cborText, cborBytes, cborMap, cborUint, cborArray } from 'file:///C:/Humanity/web/shared/canonical-cbor.js';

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

// ---- orgdel15: the receiver's cap (X2: "assembles one Σ at a time per organisation (at most SUMMARY_MAX and
// one part)") against the writer's untrimmable Σ (V5: members, roles, settings, owner, keeper, dispute,
// transfers, decided and pending are never left out). The pieces above are v15-volume-costs.mjs lines 1-44, unchanged.
const SUMMARY_MAX = 2 * MIB, RECEIVER_CAP = SUMMARY_MAX + Math.floor(PART_CHARS * 3 / 4);
const untrim = (N, decided, pending) => summary({ N, roles: 8, invites: 0, open: 0, standing: 0, decided, losses: 0, pending });
for (const [label, d, p] of [['honest volume (60 decisions, 30 waiting pages, as v15-volume-costs part 2)', 60, 30], ['a full volume of decisions (4,744) and PENDING_MAX waiting pages (1,024)', 4744, 1024]]) {
  let lo = 1, hi = 3000; while (lo < hi) { const mid = (lo + hi) >> 1; if (untrim(mid, d, p) > RECEIVER_CAP) hi = mid; else lo = mid + 1; }
  console.log(`${label}: the untrimmable summary passes the receiver's cap (${RECEIVER_CAP} bytes) at ${lo} members (${mib(untrim(lo, d, p))}); at 250: ${mib(untrim(250, d, p))}, at 500: ${mib(untrim(500, d, p))}`);
}
