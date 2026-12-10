// v16-shipped-signer.mjs: does the website sign a turn deterministically through the code it ships? (design v16, V4
// and assumption 16, LV2; the v15 delivery review's check of v14 item 7, whose orgdel15-hedged.mjs this extends)
//
// V4 needs one object for one turn on two devices: an object's id covers its signature, so the signature must be the
// deterministic ML-DSA-65 variant. v15 said the website "passes { extraEntropy: false } for turns", but the tests that
// check byte-identity sign with their own options, while the page signs through web/chat/pq.js pqSignMessage, which
// calls ml_dsa65.sign(messageBytes, secretKey) with no options (hedged).
//   v15 (red): the check signs through noble with { extraEntropy: false } (as scripts/tests/pq-cross.test.js does) and
//     passes; the shipped path is never run.
//   v16: the website's turn signer is one shipped function that passes { extraEntropy: false }, and the test signs
//     through it, loaded from the shipped file (here pq.js itself, run with a window object and the vendored bundle).
//     Passes, votes and requests need no determinism and keep the hedged call; the pass fixture compares the signed
//     text byte for byte and checks each side's signature verifies on the other, rather than comparing signatures.
// This script loads the shipped web/chat/pq.js (its bundle URL pointed at the vendored file) and signs one turn's
// bytes twice through window.pqSignMessage, then twice through a deterministic signer of the shape v16 names, and
// once more through noble directly as the v15 test does. The positive control: noble with extraEntropy false, twice.
// Run from the round-eight folder: node scripts/v16-shipped-signer.mjs <path to the repository root>
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
const REPO = process.argv[2] || path.resolve('../../../..');
const bundleUrl = pathToFileURL(path.join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href;
const noble = await import(bundleUrl);
const src = fs.readFileSync(path.join(REPO, 'web', 'chat', 'pq.js'), 'utf8').replace("'/shared/vendor/noble-pq.bundle.js'", JSON.stringify(bundleUrl));
const window = {};
new Function('window', 'btoa', 'atob', src)(window, (s) => Buffer.from(s, 'binary').toString('base64'), (s) => Buffer.from(s, 'base64').toString('binary'));
const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(7));
const turn = new TextEncoder().encode('hum/org-entry/v1 turn: vol 3, after p1201, summary 9f..., summary_len 150528');
const same = (a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b)) === 0;
const id = (sig) => noble.blake3(new Uint8Array([...turn, ...sig])).slice(0, 8).reduce((s, x) => s + x.toString(16).padStart(2, '0'), '');
// the positive control, as scripts/tests/pq-cross.test.js signs
const c1 = noble.ml_dsa65.sign(turn, kp.secretKey, { extraEntropy: false }), c2 = noble.ml_dsa65.sign(turn, kp.secretKey, { extraEntropy: false });
console.log(`Positive control, noble with extraEntropy false (what the v15 test runs): two signatures equal: ${same(c1, c2)}; object ids ${id(c1)} and ${id(c2)}`);
// the shipped path as it is
const s1 = await window.pqSignMessage(kp.secretKey, turn), s2 = await window.pqSignMessage(kp.secretKey, turn);
console.log(`v15, through the shipped web/chat/pq.js pqSignMessage: two signatures equal: ${same(s1, s2)}; object ids ${id(s1)} and ${id(s2)}${same(s1, s2) ? '' : ' (two objects for one turn: V4 fails on the website while its test passes)'}`);
console.log(`  each verifies: ${noble.ml_dsa65.verify(s1, turn, kp.publicKey) && noble.ml_dsa65.verify(s2, turn, kp.publicKey)}`);
// v16: one shipped turn signer passing { extraEntropy: false }, of the shape pqSignMessage has (loaded the same way)
const v16src = src.replace('return m.ml_dsa65.sign(messageBytes, secretKey);', 'return m.ml_dsa65.sign(messageBytes, secretKey, opts);').replace('async function pqSignMessage(secretKey, messageBytes) {', 'async function pqSignMessage(secretKey, messageBytes, opts) {');
const w16 = {};
new Function('window', 'btoa', 'atob', v16src)(w16, (s) => Buffer.from(s, 'binary').toString('base64'), (s) => Buffer.from(s, 'base64').toString('binary'));
const pqSignTurn = (sk, bytes) => w16.pqSignMessage(sk, bytes, { extraEntropy: false });
const d1 = await pqSignTurn(kp.secretKey, turn), d2 = await pqSignTurn(kp.secretKey, turn);
console.log(`v16, through a shipped turn signer passing { extraEntropy: false }: two signatures equal: ${same(d1, d2)}; object ids ${id(d1)} and ${id(d2)}; equal to noble's deterministic signature (and so to Rust's, pq-cross): ${same(d1, c1)}`);
const red = same(c1, c2) && !same(s1, s2), green = same(d1, d2) && same(d1, c1);
console.log(`\nSummary: the control is deterministic (${same(c1, c2)}); the shipped path as it is makes two objects of one turn (red: ${red}); v16's shipped turn signer makes one, byte-identical with the test's (green: ${green}). (v16-shipped-signer patches pq.js only in this script's memory to show the shape; the code change is the implementation round's.)`);
