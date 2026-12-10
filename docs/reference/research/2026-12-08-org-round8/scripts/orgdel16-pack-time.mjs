// orgdel16: the main-thread cost of the shipped packer (first-fit, re-serialising the whole note for
// every pass it tries), as the pump calls it twice per delivery (passesWithin, then packNotes).
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const REPO = process.argv[2];
const om = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-mail.js')).href);
const ORG = 'a'.repeat(64);
const pass = () => ({ pass: '{"v":1,"aud":"united-humanity.us","serial":"' + 'a'.repeat(32) + '","until":20980,"sig":"' + 'S'.repeat(4412) + '"}', from: 'k'.repeat(3904) });
for (const n of (process.argv[3] || "1,6,62,200").split(",").map(Number)) {
  const ps = Array.from({ length: n }, pass);
  const t0 = performance.now();
  const r = om.passesWithin(ORG, [], ps, 6);
  om.packNotes(ORG, [], r.go);
  const ms = performance.now() - t0;
  console.log(`${String(n).padStart(3)} waiting passes: ${ms.toFixed(1)} ms of packing in one pump step`);
}
