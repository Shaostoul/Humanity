// v17-summary-len.mjs: is a turn whose stated summary_len is not its summary's length refused? (design v17, S2, X2; the
// v16 rules review, finding 7.) A turn signs Sigma's hash and its byte length (`summary_len`). A member holding the
// turn's past rebuilds Sigma by the fold and compares the hash; a newcomer or restored install assembles Sigma from
// parts, at most `summary_len` bytes (X2), and checks the hash after.
// v16 (red): S2 refuses a summary_len past SUMMARY_LIMIT; nothing compares it with the summary its hash names, so a
//   leader who states it wrong gets a turn every member accepts, and no newcomer can assemble its summary.
// v17: "A turn whose summary_len is not the byte length of the summary its hash names is malformed": a member checks it
//   against the summary it rebuilt; a newcomer that assembled summary_len bytes whose hash does not match, or finds the
//   parts run past summary_len, drops the turn as malformed and asks another member for the newest turn.
// SHA-256 from node:crypto stands in for BLAKE3 (only equality matters here). Run: node scripts/v17-summary-len.mjs
import { createHash } from 'node:crypto';
const PART = 39750; // bytes a part carries (53,000 base64 characters)
const h = (b) => createHash('sha256').update(b).digest('hex');
const sigma = Buffer.alloc(1_234_567, 7); for (let i = 0; i < sigma.length; i++) sigma[i] = (i * 2654435761) >>> 24;
function member(rule, turn) { if (turn.len > 8 * 1048576) return 'refuses (past SUMMARY_LIMIT)'; if (h(sigma) !== turn.hash) return 'refuses (hash)'; if (rule === 'v17' && turn.len !== sigma.length) return 'refuses (summary_len is not its length: malformed)'; return 'accepts and follows'; }
function newcomer(turn) {
  const got = Buffer.concat(Array.from({ length: Math.ceil(sigma.length / PART) }, (_, i) => sigma.subarray(i * PART, (i + 1) * PART)));
  if (got.length > turn.len) return 'cannot assemble: the parts run past summary_len';
  if (got.length < turn.len) return 'cannot assemble: waits for bytes that never come';
  return h(got) === turn.hash ? 'assembles it and starts from the turn' : 'cannot assemble: hash';
}
let control = false, reds = 0, greens = 0;
for (const [label, turn] of [['(1) Positive control: summary_len stated right', { hash: h(sigma), len: sigma.length }], ['(2) summary_len understated by 1 byte', { hash: h(sigma), len: sigma.length - 1 }], ['(3) summary_len overstated by a part', { hash: h(sigma), len: sigma.length + PART }]]) {
  const m16 = member('v16', turn), m17 = member('v17', turn), n = newcomer(turn);
  console.log(`${label}: v16 members ${m16}; v17 members ${m17}; a newcomer ${n}`);
  if (label.startsWith('(1)')) control = m16.startsWith('accepts') && m17.startsWith('accepts') && n.startsWith('assembles');
  else { if (m16.startsWith('accepts') && !n.startsWith('assembles')) reds++; if (m17.startsWith('refuses')) greens++; }
}
console.log(`\nSummary: the control is accepted and assembled under both (${control ? 'yes' : 'NO'}); under v16 members follow a turn no newcomer can start from in ${reds} of 2 cases; under v17 every member refuses it as malformed in ${greens} of 2.`);
