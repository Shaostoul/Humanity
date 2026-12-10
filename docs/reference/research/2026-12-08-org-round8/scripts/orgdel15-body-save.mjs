// orgdel15: the website saves its WHOLE organisation copy as one sealed part (web/pages/orgs-app.js
// saveBody -> web/shared/org-store.js seal: JSON.stringify(body), AES-256-GCM, one IndexedDB put) after
// every note it takes (take() line ~400, takeLive, takeBatch). Section 6 decided "stored in parts so a
// save never rewrites the whole copy". This measures one save's stringify + encrypt on this desktop
// (IndexedDB's structured clone and disk write come on top), at the sizes a join reaches, and the total
// a join of 8,200 entries arriving 2 per note (the built packer) costs when every note saves the body.
import { webcrypto as wc } from 'node:crypto';
const ENTRY = 8501; // a stored entry's JSON, design section 6 (org-log-v1.json fixture average)
const sub = (i) => ({ object_type: 'org_entry', author_public_key_b64: 'A'.repeat(2603), payload_b64: 'B'.repeat(ENTRY - 2603 - 4412 - 120), signature_b64: 'C'.repeat(4412), created_at: 1800000000000 + i });
const key = await wc.subtle.importKey('raw', new Uint8Array(32), 'AES-GCM', false, ['encrypt']);
async function saveCost(n) {
  const body = { logs: { org: Array.from({ length: n }, (_, i) => sub(i)) }, outbox: [], pins: { pins: {}, changes: {} }, hw: {} };
  const t0 = performance.now();
  const text = new TextEncoder().encode(JSON.stringify(body));
  await wc.subtle.encrypt({ name: 'AES-GCM', iv: new Uint8Array(12) }, key, text);
  return { ms: performance.now() - t0, mb: text.length / 1e6 };
}
for (const n of [1000, 4000, 8200]) { const c = await saveCost(n); console.log(`${n} entries: body ${c.mb.toFixed(1)} MB, one save's stringify+encrypt ${c.ms.toFixed(0)} ms here`); }
const per = (await saveCost(8200)).ms / 8200;
let total = 0, bytes = 0; for (let k = 2; k <= 8200; k += 2) { total += per * k; bytes += k * ENTRY; }
console.log(`a join of 8,200 entries, 2 a note, saving the whole body after each note: ${(total / 60000).toFixed(1)} minutes of stringify+encrypt here, ${(bytes / 1e9).toFixed(0)} GB written to IndexedDB`);
