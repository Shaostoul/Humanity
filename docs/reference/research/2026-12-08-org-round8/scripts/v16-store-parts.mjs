// v16-store-parts.mjs: what does saving an organisation copy cost during a join, per storage layout? (design v16,
// section 6's website store, X5, D10; the v15 delivery review, B4, whose orgdel15-body-save.mjs measures the build)
//
// Three layouts, each measured here as stringify + AES-256-GCM (IndexedDB's structured clone and the disk write come
// on top, so these are floors), during a join of 8,200 entries arriving as notes at T8's 1 a second:
//   (A) the build (red): the whole copy sealed as one part after every note (orgs-app.js take -> org-store.js seal);
//       v15's section 6 said "stored in parts so a save never rewrites the whole copy" without saying what a part is,
//       and one part per organisation meets those words while rewriting everything.
//   (B) the critic's line: one part per organisation, saved once per batch with a 2-second debounce.
//   (C) v16: X5's "one record per object" made the store's unit everywhere: each entry (turn, summary part) sealed and
//       put once when stored, deleted when the store drops it; the small changing state (outbox, heads, the door's
//       marks and named tags, the pins) one record saved once per batch with the same debounce.
// The positive control: a group of 100 entries, where every layout is cheap. Entry size: 8,501 bytes of JSON (the
// org-log-v1.json fixture average, section 6). Notes carry 2 entries (today's packer) or 7 (D6's).
// Run from the round-eight folder: node scripts/v16-store-parts.mjs
import { webcrypto as wc } from 'node:crypto';
const ENTRY = 8501, SMALL = 64 * 1024;
const sub = (i) => ({ object_type: 'org_entry', author_public_key_b64: 'A'.repeat(2603), payload_b64: 'B'.repeat(ENTRY - 2603 - 4412 - 120), signature_b64: 'C'.repeat(4412), created_at: 1800000000000 + i });
const key = await wc.subtle.importKey('raw', new Uint8Array(32), 'AES-GCM', false, ['encrypt']);
async function seal(obj) { const t = new TextEncoder().encode(JSON.stringify(obj)); await wc.subtle.encrypt({ name: 'AES-GCM', iv: new Uint8Array(12) }, key, t); return t.length; }
async function timeIt(fn) { const t0 = performance.now(); const b = await fn(); return { ms: performance.now() - t0, bytes: b }; }
// rates measured once: ms per byte for one large seal, and per small seal
const big = await timeIt(() => seal({ logs: { org: Array.from({ length: 4000 }, (_, i) => sub(i)) } }));
const perByte = big.ms / big.bytes;
let smallMs = 0; for (let i = 0; i < 200; i++) smallMs += (await timeIt(() => seal(sub(i)))).ms; smallMs /= 200;
const stateMs = (await timeIt(() => seal({ outbox: 'x'.repeat(SMALL) }))).ms;
console.log(`Measured here: ${(perByte * 1e6).toFixed(1)} ms per MB of copy sealed; ${smallMs.toFixed(2)} ms to seal one entry; ${stateMs.toFixed(2)} ms to seal the 64 KiB state record.`);
function join(entries, perNote) {
  const notes = Math.ceil(entries / perNote); const debounce = 2; // notes arrive 1 a second, so a 2-second debounce saves every 2 notes
  let A = { ms: 0, bytes: 0 }, B = { ms: 0, bytes: 0 }, C = { ms: 0, bytes: 0 };
  for (let k = 1; k <= notes; k++) {
    const held = Math.min(entries, k * perNote) * ENTRY;
    A.ms += held * perByte; A.bytes += held;
    if (k % debounce === 0 || k === notes) { B.ms += held * perByte; B.bytes += held; C.ms += stateMs; C.bytes += SMALL; }
    const fresh = Math.min(perNote, entries - (k - 1) * perNote); C.ms += fresh * smallMs; C.bytes += fresh * ENTRY;
  }
  return { notes, A, B, C };
}
const fmt = (x) => `${x.ms >= 60000 ? (x.ms / 60000).toFixed(1) + ' min' : (x.ms / 1000).toFixed(1) + ' s'} sealing, ${x.bytes >= 1e9 ? (x.bytes / 1e9).toFixed(1) + ' GB' : (x.bytes / 1e6).toFixed(0) + ' MB'} written`;
let reds = 0, greens = 0, control = 0;
for (const [label, entries, perNote] of [['Positive control: a group of 100 entries, 2 a note', 100, 2], ['A join of 8,200 entries, 2 a note (today\'s packer)', 8200, 2], ['A join of 8,200 entries, 7 a note (D6)', 8200, 7], ['"Check the whole history": 10,000 entries, 7 a note', 10000, 7]]) {
  const r = join(entries, perNote);
  console.log(`\n${label} (${r.notes} notes):\n  (A) the build, whole copy per note:        ${fmt(r.A)}\n  (B) the critic's line, whole copy per batch: ${fmt(r.B)}\n  (C) v16, one record per object:             ${fmt(r.C)}`);
  const copy = entries * ENTRY;
  if (entries === 100) { if (r.A.ms < 5000 && r.C.ms < 5000) control++; }
  else { if (r.A.bytes > 20 * copy) reds++; if (r.C.bytes < 4 * copy) greens++; }
  if (entries !== 100) console.log(`  written per byte of the copy: (A) ${(r.A.bytes / copy).toFixed(0)} times, (B) ${(r.B.bytes / copy).toFixed(0)} times, (C) ${(r.C.bytes / copy).toFixed(2)} times`);
}
console.log(`\nSummary: the small group is cheap in every layout (${control} of 1); the whole-copy layout v15's words allowed writes the copy many times over in ${reds} of 3 joins; v16's one record per object writes it once plus the small state record per batch (under 4 times the copy) in ${greens} of 3. The critic's debounce halves (A) and stays quadratic in the copy's size.`);
