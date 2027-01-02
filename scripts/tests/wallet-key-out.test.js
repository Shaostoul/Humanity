// The old wallet's key comes out of the 24 words exactly as the app and the website made it
// (docs/design/wallet.md). The three values are the ones both were held to until the wallet left on
// 2027-01-01, for the frozen phrase of the seed [7;32]; they are published test values, nobody's key.
// Run: node --test scripts/tests/wallet-key-out.test.js
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const crypto = require('crypto');
const fs = require('fs');
const os = require('os');
const path = require('path');
const { spawnSync } = require('child_process');

const SCRIPT = path.join(__dirname, '..', 'wallet-key-out.js');
const { seedFromWords, walletFromSeed, base58 } = require(SCRIPT);

const PHRASE = 'alpha deal scrub';
const SEED = Buffer.alloc(32, 7);
const SECRET = 'd883ea7c52a0db010de32a89fef61181bda081710736b236c1184ff224496e73';
const PUB = 'a697fa9ba1a4794c49a86dd87a3798b61775c9e436848e3331df855b84f56e5e';
const ADDRESS = 'CDK69dGcrdKp2LFhmeKGnCg3mFv6ZhpPLHvqqgQB5vGd';

/** The 24 words of 32 bytes, worked out here on their own. */
function wordsOf(seed) {
  const list = fs.readFileSync(path.join(__dirname, '..', '..', 'web', 'chat', 'bip39-english.js'), 'utf8')
    .match(/"[a-z ]+"/g).map((s) => s.slice(1, -1)).join('').trim().split(' ');
  assert.equal(list.length, 2048);
  const bits = [...seed, crypto.createHash('sha256').update(seed).digest()[0]].map((b) => b.toString(2).padStart(8, '0')).join('');
  return bits.match(/.{11}/g).map((b) => list[parseInt(b, 2)]).join(' ');
}

test('the 24 words give the same key and address the wallet had', async () => {
  const words = wordsOf(SEED);
  assert.ok(words.startsWith(PHRASE) && words.endsWith('bright truly'), 'the frozen phrase');
  assert.deepEqual(seedFromWords(`  ${words.toUpperCase().replace(/ /g, '\n')} `), SEED, 'capitals and line ends do not matter');
  const w = await walletFromSeed(seedFromWords(words));
  assert.equal(w.secret.toString('hex'), SECRET);
  assert.equal(w.pub.toString('hex'), PUB);
  assert.equal(w.address, ADDRESS);
  assert.equal(w.text, base58(Buffer.from(SECRET + PUB, 'hex')), 'the key as text is the secret, then the public key');
  assert.equal(Buffer.from(JSON.parse(w.list)).toString('hex'), SECRET + PUB);
  assert.notEqual(w.secret.toString('hex'), SEED.toString('hex'), 'never the phrase itself');
});

test('a wrong phrase is refused without repeating any of it', () => {
  const words = wordsOf(SEED).split(' ');
  const swap = [...words]; [swap[0], swap[1]] = [swap[1], swap[0]];
  const typo = [...words]; typo[4] = 'zzzz';
  for (const [bad, says] of [[words.slice(1), /23 words/], [swap, /changed places/], [typo, /Word number 5/]]) {
    assert.throws(() => seedFromWords(bad.join(' ')), (e) => says.test(e.message) && !/zzzz|alpha|deal/.test(e.message));
  }
});

test('the script writes the key only on a yes, and shows neither words nor key', () => {
  for (const [answer, files] of [['no', 0], ['yes', 1]]) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'wallet-key-out-'));
    try {
      const r = spawnSync(process.execPath, [SCRIPT], { cwd: dir, input: `${wordsOf(SEED)}\n${answer}\n`, encoding: 'utf8' });
      const wrote = fs.readdirSync(dir);
      assert.equal(r.status, 0, r.stderr);
      assert.ok(r.stdout.includes(ADDRESS), r.stdout);
      assert.equal(wrote.length, files, `${answer}: ${wrote}`);
      const key = base58(Buffer.from(SECRET + PUB, 'hex'));
      assert.ok(!r.stdout.includes(PHRASE) && !r.stdout.includes(key), 'nothing secret on the screen');
      if (files) assert.ok(fs.readFileSync(path.join(dir, wrote[0]), 'utf8').includes(key));
    } finally { fs.rmSync(dir, { recursive: true, force: true }); }
  }
});

test('the script reaches for no network', () => {
  const code = fs.readFileSync(SCRIPT, 'utf8').replace(/^\s*\/\/.*$/gm, '');
  assert.ok(!/fetch\(|require\('(https?|net|tls|dgram|dns)'\)|https?:\/\//.test(code));
});
