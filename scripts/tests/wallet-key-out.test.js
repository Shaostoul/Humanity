// The old wallet's key comes out of the 24 words exactly as the app and the website made it
// (docs/design/wallet.md). The three values are the ones both were held to until the wallet left on
// 2027-01-01, for the frozen phrase of the seed [7;32]; they are published test values, nobody's key.
// Run: node --test scripts/tests/wallet-key-out.test.js
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const { execFileSync, spawn, spawnSync } = require('child_process');

const SCRIPT = path.join(__dirname, '..', 'wallet-key-out.js');
const { seedFromWords, walletFromSeed, base58, refuse, main } = require(SCRIPT);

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
  assert.equal(w.address, ADDRESS);
  assert.equal(w.pair.toString('hex'), SECRET + PUB, 'the secret, then the public key');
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

/** One run with somebody at the keyboard who gives `answers`: what was said, asked and written. */
async function run(key, answers) {
  const folder = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'wallet-key-out-'));
  const said = [], asked = [];
  try {
    await main({ say: (t) => said.push(t), ask: async (q, hide) => { asked.push([q, !!hide]); return answers.shift(); } }, { key, folder });
    const files = fs.readdirSync(folder).map((f) => path.join(folder, f));
    const others = !files[0] ? null : process.platform === 'win32'
      ? (execFileSync('icacls', [files[0]], { encoding: 'utf8' }).match(/:\([^\r\n]*\)/g) || []).length - 1
      : fs.statSync(files[0]).mode & 0o077;
    return { said: said.join('\n'), asked, others, written: files.map((f) => fs.readFileSync(f, 'utf8')) };
  } finally { fs.rmSync(folder, { recursive: true, force: true }); }
}

test('step 1 shows the address and stops; step 2 writes the key after a yes, for that person alone', async () => {
  const words = wordsOf(SEED), key = base58(Buffer.from(SECRET + PUB, 'hex'));
  const first = await run(false, [words]);
  assert.match(first.said, /^Nobody from HumanityOS ever asks for your 24 words, and no website needs them/, 'said before anything else');
  assert.deepEqual([first.asked.map((a) => a[1]), first.written.length], [[true], 0], 'one question, hidden, and no file');
  const no = await run(true, [words, 'no']), yes = await run(true, [words, 'yes']);
  assert.equal(no.written.length, 0);
  assert.ok(yes.written[0].includes(key) && yes.written[0].includes(JSON.stringify([...Buffer.from(SECRET + PUB, 'hex')])));
  assert.equal(yes.others, 0, 'nobody else may read the file');
  assert.match(yes.said, /Delete the file now/);
  for (const r of [first, no, yes]) {
    assert.ok(r.said.includes(ADDRESS) && !r.said.includes(PHRASE) && !r.said.includes(key), 'the address, and nothing secret');
  }
});

test('it does not run with the words in the command, through a pipe, or under a debugger', () => {
  const words = wordsOf(SEED), tty = { isTTY: true };
  assert.equal(refuse([], [], {}, tty), null);
  assert.equal(refuse(['--key'], [], {}, tty), null);
  assert.match(refuse(words.split(' '), [], {}, tty), /Never give the 24 words/);
  assert.match(refuse([], ['--inspect-brk=9229'], {}, tty), /debugger/);
  assert.match(refuse([], [], { NODE_OPTIONS: '--max-old-space-size=99 --inspect' }, tty), /debugger/);
  const piped = spawnSync(process.execPath, [SCRIPT], { input: `${words}\n`, encoding: 'utf8' });
  assert.equal(piped.status, 1);
  assert.match(piped.stderr, /your own keyboard/);
  assert.equal(piped.stdout, '');
});

// A real terminal, by util-linux's `script`: what the program draws there is all a person beside you could read.
test('in a real terminal the words are not shown while they are typed', { skip: process.platform !== 'linux' && 'needs script of util-linux' }, async () => {
  const words = wordsOf(SEED);
  const child = spawn('script', ['-qec', `"${process.execPath}" "${SCRIPT}"`, '/dev/null']);
  let out = '', sent = false;
  child.stdout.on('data', (d) => { out += d; if (!sent && out.includes('not shown): ')) { sent = true; child.stdin.write(`${words}\r`); } });
  const code = await new Promise((done) => child.on('close', done));
  assert.equal(code, 0, out);
  assert.ok(out.includes(ADDRESS), out);
  assert.ok(!words.split(' ').slice(0, 6).some((w) => w.length > 4 && out.includes(w)), 'none of the words on the screen');
});

test('the script reaches for no network', () => {
  const code = fs.readFileSync(SCRIPT, 'utf8').replace(/^\s*\/\/.*$/gm, '');
  assert.ok(!/fetch\(|require\('(https?|net|tls|dgram|dns)'\)|https?:\/\//.test(code));
});
