#!/usr/bin/env node
// Gives back the key of an old HumanityOS wallet, so that coins in it can be moved out.
//
//   node scripts/wallet-key-out.js
//
// The wallet left HumanityOS on 2027-01-01 (docs/design/wallet.md). Its key was worked out from the 24
// words under a label of its own, which no other wallet app knows, so the 24 words typed into another
// wallet open a different, empty one. This works the key out the same way and hands it over in the two
// forms other Solana wallets take.
//
// It uses no internet and sends nothing. It asks for the words on your own screen without showing them,
// shows the wallet's ADDRESS first (public: look it up to see whether anything is in it), and writes the
// key to a file only when you say so. Whoever has that file has the coins; your identity cannot be worked
// out from it.
//
// Held by scripts/tests/wallet-key-out.test.js: the same known answer the app and the website were held to.
'use strict';

const crypto = require('crypto');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { pathToFileURL } = require('url');

const ROOT = path.join(__dirname, '..');
const LABEL = 'hum/ed25519-wallet/v1';
const BASE58 = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';
// What stands before the 32 bytes of an Ed25519 key in the form Node reads (RFC 8410).
const PKCS8_ED25519 = Buffer.from('302e020100300506032b657004220420', 'hex');

function base58(bytes) {
  let n = BigInt('0x' + (Buffer.from(bytes).toString('hex') || '0')), out = '';
  while (n > 0n) { out = BASE58[Number(n % 58n)] + out; n /= 58n; }
  for (const b of bytes) { if (b !== 0) break; out = '1' + out; }
  return out;
}

/** The 32 bytes the 24 words stand for. Throws in plain words when they cannot be right. */
function seedFromWords(text) {
  const box = { window: {}, console };
  vm.runInNewContext(fs.readFileSync(path.join(ROOT, 'web', 'chat', 'bip39-english.js'), 'utf8'), box);
  const list = box.window.BIP39_ENGLISH;
  const words = String(text).toLowerCase().trim().split(/\s+/).filter(Boolean);
  if (words.length !== 24) throw new Error(`That is ${words.length} words. The recovery phrase has 24.`);
  let bits = '';
  words.forEach((word, i) => {
    const at = list.indexOf(word);
    // The place and not the word, so that no part of the phrase is left on the screen.
    if (at < 0) throw new Error(`Word number ${i + 1} is not on the list of words. Check its spelling.`);
    bits += at.toString(2).padStart(11, '0');
  });
  const seed = Buffer.from(bits.slice(0, 256).match(/.{8}/g).map((b) => parseInt(b, 2)));
  if (crypto.createHash('sha256').update(seed).digest()[0] !== parseInt(bits.slice(256), 2)) {
    throw new Error('These are 24 words of the list, but not a phrase: one is wrong, or two have changed places.');
  }
  return seed;
}

/** The old wallet's key and address, from the phrase's 32 bytes. */
async function walletFromSeed(seed) {
  const { blake3 } = await import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  const secret = Buffer.from(blake3.create({ context: new TextEncoder().encode(LABEL), dkLen: 32 }).update(seed).digest());
  const key = crypto.createPrivateKey({ key: Buffer.concat([PKCS8_ED25519, secret]), format: 'der', type: 'pkcs8' });
  const pub = Buffer.from(crypto.createPublicKey(key).export({ format: 'jwk' }).x, 'base64url');
  const pair = Buffer.concat([secret, pub]);
  return { secret, pub, address: base58(pub), text: base58(pair), list: JSON.stringify([...pair]) };
}

/** Asks lines on the terminal, one reader for all of them. `hide` shows nothing of what is typed or pasted. */
function terminal() {
  const readline = require('readline');
  const { Writable } = require('stream');
  let quiet = false;
  const output = new Writable({ write(chunk, enc, done) { if (!quiet) process.stdout.write(chunk, enc); done(); } });
  const rl = readline.createInterface({ input: process.stdin, output, terminal: !!process.stdin.isTTY });
  const lines = rl[Symbol.asyncIterator]();
  return {
    async ask(question, hide) {
      process.stdout.write(question);
      quiet = !!hide;
      const line = await lines.next();
      quiet = false;
      if (hide) process.stdout.write('\n');
      return line.done ? '' : line.value;
    },
    close() { rl.close(); },
  };
}

async function main(term) {
  console.log('The key of an old HumanityOS wallet. Nothing is sent anywhere, and no internet is used.\n');
  const wallet = await walletFromSeed(seedFromWords(await term.ask('Your 24 words, in order, on one line (they are not shown): ', true)));
  console.log(`\nThe wallet's address:  ${wallet.address}`);
  console.log('Look it up on any Solana explorer. If nothing is in it, you are done: close this window.\n');
  const yes = await term.ask('Write its key to a file here, to bring it into another Solana wallet? Type yes: ');
  if (yes.trim().toLowerCase() !== 'yes') return console.log('Nothing was written.');
  const file = path.resolve(`old-wallet-key-${wallet.address.slice(0, 6)}.txt`);
  fs.writeFileSync(file, [
    'WHOEVER HAS THIS FILE HAS THE COINS. Delete it once they are moved.', '',
    `Address: ${wallet.address}`, '',
    'The key as text, for "import a private key" in most Solana wallets:', wallet.text, '',
    'The same key as a list of numbers, for the Solana command line:', wallet.list, '',
  ].join('\n'), { mode: 0o600, flag: 'wx' });
  console.log(`\nWritten: ${file}`);
  console.log('1. In a Solana wallet you trust, choose to import a private key and paste the text.');
  console.log('2. Send everything to a fresh address of that wallet.');
  console.log('3. Delete the file, and empty the bin.');
}

module.exports = { seedFromWords, walletFromSeed, base58 };
if (require.main === module) {
  const term = terminal();
  main(term).catch((e) => { console.error(`\n${e.code === 'EEXIST' ? 'The file is there already. Nothing was changed.' : e.message}`); process.exitCode = 1; }).finally(() => term.close());
}
