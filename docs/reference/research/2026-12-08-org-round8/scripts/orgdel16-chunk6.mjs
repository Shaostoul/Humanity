// orgdel16: with CHUNK_IDS 6 instead of 7, how many windows of real entries still split in two notes?
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const REPO = process.argv[2];
const om = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-mail.js')).href);
const org = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-log.js')).href);
const b = org.parseBundle(fs.readFileSync(path.join(REPO, 'scripts', 'tests', 'fixtures', 'org-log-v1.json'), 'utf8'));
for (const w of [5, 6, 7]) {
  let split = 0, n = 0;
  for (let i = 1; i + w <= b.objects.length; i++) { n++; if (om.packNotes(b.org, b.objects.slice(i, i + w)).length > 1) split++; }
  console.log(`windows of ${w}: ${split} of ${n} split into two notes`);
}
