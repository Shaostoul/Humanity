// orgdel16: does a delivery of CHUNK_IDS (7) real entries fit one note under the SHIPPED packer
// (web/shared/org-mail.js packNotes, NOTE_BYTES_MAX 53,000 carried bytes)? The entries are the frozen
// real log scripts/tests/fixtures/org-log-v1.json (signed objects in the carried shape). The join is
// queued as chunked(all ids) (src/engine/org_mail.rs:357, orgs-app.js take), 7 ids a delivery.
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const REPO = process.argv[2];
const om = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-mail.js')).href);
const org = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-log.js')).href);
const text = fs.readFileSync(path.join(REPO, 'scripts', 'tests', 'fixtures', 'org-log-v1.json'), 'utf8');
const b = org.parseBundle(text);
const subs = b.objects;
const sizes = subs.map((s) => om.carriedBytes(om.bareNote(b.org).replace('[]', '[' + JSON.stringify(s) + ']')) - om.carriedBytes(om.bareNote(b.org)));
console.log(`${subs.length} real entries; carried bytes each: min ${Math.min(...sizes)}, mean ${Math.round(sizes.reduce((a, x) => a + x, 0) / sizes.length)}, max ${Math.max(...sizes)}; CHUNK_IDS ${om.CHUNK_IDS}, NOTE_BYTES_MAX ${om.NOTE_BYTES_MAX}`);
// positive control: 1 entry is 1 note
console.log('control: one entry ->', om.packNotes(b.org, subs.slice(1, 2)).length, 'note');
const counts = [];
for (let i = 1; i + 7 <= subs.length; i++) counts.push(om.packNotes(b.org, subs.slice(i, i + 7)).map((n) => om.parseNote(n.text).objects.length).join('+'));
console.log('each window of 7 consecutive entries packs as:', [...new Set(counts)].map((c) => `${c} (${counts.filter((x) => x === c).length} of ${counts.length})`).join(', '));
const per = Math.floor(om.NOTE_BYTES_MAX / (sizes.reduce((a, x) => a + x, 0) / sizes.length));
for (const n of [8200, 10000]) {
  const items = Math.ceil(n / 7);
  const notesNow = items * om.packNotes(b.org, subs.slice(1, 8)).length;
  console.log(`a join of ${n} entries: ${items} deliveries of 7 -> about ${notesNow} notes (${(notesNow / 60).toFixed(0)} min at 1 a second); packed by bytes across deliveries, about ${Math.ceil(n / per)} notes (${per} a note); section 6 says ${n === 8200 ? '1,176' : '1,429'}`);
}
// The frames as sealedPut builds them (inner padded to the buckets, ML-KEM ciphertext, AES-GCM tag,
// base64), with a real-size org_pass (4,513) and keys of 3,904 hex characters.
const enc = new TextEncoder();
const b64len = (n) => Math.ceil(n / 3) * 4;
const KEY = 'k'.repeat(3904), PASS = 'p'.repeat(4513);
function frameLen(text) {
  const inner = { v: 2, from: KEY, to: KEY, ts: 1800000000000, text, sig: 'x'.repeat(b64len(3309)) };
  const bare = enc.encode(JSON.stringify(inner)).length;
  const bucket = [256, 1024, 4096, 16384, 32768, 65536].find((x) => bare + 12 <= x) || (bare + 12);
  const innerLen = bare + Math.max(0, bucket - bare - 12) + 9;
  const content = JSON.stringify({ v: 2, ek_ct_b64: 'e'.repeat(b64len(1088)), nonce_b64: 'n'.repeat(b64len(12)), ct_b64: 'c'.repeat(b64len(innerLen + 16)) });
  return JSON.stringify({ type: 'dm_put', to: KEY, content, org_pass: PASS, ref: 'orgs-' + '0'.repeat(24) }).length;
}
let perDelivery = 0, n7 = 0;
for (let i = 1; i + 7 <= subs.length; i++) { perDelivery += om.packNotes(b.org, subs.slice(i, i + 7)).reduce((a, nn) => a + frameLen(nn.text), 0); n7++; }
perDelivery /= n7;
let six = 0, n6 = 0;
for (let i = 1; i + 6 <= subs.length; i++) { six += om.packNotes(b.org, subs.slice(i, i + 6)).reduce((a, nn) => a + frameLen(nn.text), 0); n6++; }
six /= n6;
for (const n of [8200, 10000]) {
  console.log(`bytes on the wire for ${n} entries: as built (7 a delivery) ${(Math.ceil(n / 7) * perDelivery / 2 ** 20).toFixed(0)} MiB; with 6 a delivery ${(Math.ceil(n / 6) * six / 2 ** 20).toFixed(0)} MiB; D4's reserve stops histories at 192 MiB a day at the default`);
}
