// v17-member-cap.mjs: does the group stay under MEMBER_CAP when leaders invite at once? (design v17, X2, the fold's
// acceptance rule, LV12, section 9; the v16 delivery review, finding 8: v16's cap was an app check, "No invitation while
// the members and open invitations in this app's state reach MEMBER_CAP", and v16-summary-limit.mjs printed the
// guarantee as a bare line.) The summary pieces are v16-summary-limit.mjs lines 7-44, unchanged (real bytes from the
// house canonical CBOR encoder, web/shared/canonical-cbor.js).
// v16 (red): each leader's app checks its own state; the fold applies every acceptance whose invitation is valid.
// v17: the fold refuses an acceptance that would pass MEMBER_CAP (`refused: cap`): acceptances are applied in the
//   fold's order (causal, concurrent ones by the smaller entry id; with a book, the page order, B3), so every phone
//   holding the same entries refuses the same ones.
// Parts: (1) control: one leader invites 100 at 3,300 members; (2) two leaders each invite 100 at 3,300, neither seeing
// the other's; (3) a leader whose app is changed invites 2,000; (4) the same set of acceptances delivered in 20
// shuffled orders: do the v17 folds agree on who is a member?
// Deterministic. Run from the round-eight folder: node scripts/v17-member-cap.mjs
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

const SUMMARY_LIMIT = 8 * MIB, MEMBER_CAP = 3400;
const full = (N) => summary({ N, roles: 8, invites: 0, open: 0, standing: 0, decided: 4744, losses: 0, pending: 1024 });
// acceptances: { id, leader, n } with id a pseudo-random entry id; base members 3,300
function acceptances(spec) { const r = splitmix32(spec.seed); const out = []; for (const [leader, k] of spec.invites) for (let i = 0; i < k; i++) out.push({ id: Math.floor(r() * 2 ** 32), leader, n: i }); return out; }
// fold order: concurrent acceptances by the smaller entry id
function foldMembers(rule, base, accs) {
  if (rule === 'v16') return base + accs.length;
  const sorted = [...accs].sort((a, b) => a.id - b.id); let m = base; const admitted = new Set();
  for (const a of sorted) if (m < MEMBER_CAP) { m++; admitted.add(a.leader + ':' + a.n); }
  return { count: m, admitted };
}
let reds = 0, greens = 0, control = false;
for (const [label, spec] of [['(1) Positive control: one leader invites 100 at 3,300 members', { seed: 1, invites: [['Ana', 100]] }], ['(2) Two leaders each invite 100 at 3,300 members, neither seeing the other\'s', { seed: 2, invites: [['Ana', 100], ['Ben', 100]] }], ['(3) A leader whose app is changed invites 2,000 at 3,300 members', { seed: 3, invites: [['Zed', 2000]] }]]) {
  const accs = acceptances(spec); const v16 = foldMembers('v16', 3300, accs); const v17 = foldMembers('v17', 3300, accs).count;
  const s16 = full(v16), s17 = full(v17);
  console.log(`\n${label}`);
  console.log(`  v16: ${v16} members; a full volume's untrimmable summary ${(s16 / MIB).toFixed(2)} MiB -> ${s16 <= SUMMARY_LIMIT ? 'every turn valid' : 'PAST SUMMARY_LIMIT: every turn invalid (S2), the group stops at its ceiling'}`);
  console.log(`  v17: ${v17} members (${accs.length - (v17 - 3300)} acceptances refused: cap, the app telling each newcomer the group was full); summary ${(s17 / MIB).toFixed(2)} MiB -> ${s17 <= SUMMARY_LIMIT ? 'every turn valid' : 'PAST SUMMARY_LIMIT'}`);
  if (label.startsWith('(1)')) control = s16 <= SUMMARY_LIMIT && s17 <= SUMMARY_LIMIT && v16 === v17;
  else { if (s16 > SUMMARY_LIMIT) reds++; if (s17 <= SUMMARY_LIMIT && v17 <= MEMBER_CAP) greens++; }
}
{
  const accs = acceptances({ seed: 2, invites: [['Ana', 100], ['Ben', 100]] }); const ref = [...foldMembers('v17', 3300, accs).admitted].sort().join(',');
  const r = splitmix32(99); let agree = 0;
  for (let k = 0; k < 20; k++) { const sh = [...accs]; for (let i = sh.length - 1; i > 0; i--) { const j = Math.floor(r() * (i + 1)); [sh[i], sh[j]] = [sh[j], sh[i]]; } if ([...foldMembers('v17', 3300, sh).admitted].sort().join(',') === ref) agree++; }
  console.log(`\n(4) Part (2)'s acceptances delivered in 20 shuffled orders: the v17 folds admit the same 100 in ${agree} of 20`);
  if (agree === 20) greens++;
}
console.log(`\nSummary: the control stays under the cap under both (${control ? 'yes' : 'NO'}); v16 passes SUMMARY_LIMIT in ${reds} of 2 cases; v17 holds the cap in ${greens} of 3 checks (two cases and the order check).`);
