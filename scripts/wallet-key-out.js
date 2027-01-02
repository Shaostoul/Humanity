#!/usr/bin/env node
// Gives back the key of an old HumanityOS wallet, so that coins in it can be moved out.
//
//   node scripts/wallet-key-out.js          step 1: shows the wallet's address, and stops
//   node scripts/wallet-key-out.js --key    step 2: writes its key to a file, after a yes
//
// Nobody from HumanityOS ever asks for your 24 words, and no website needs them for this.
//
// The wallet left HumanityOS on 2027-01-01 (docs/design/wallet.md). Its key was worked out from the 24
// words under a label of its own, which no other wallet app knows, so the 24 words typed into another
// wallet open a different, empty one. This works the key out the same way and hands it over in the two
// forms other Solana wallets take. It goes with v1.0.
//
// THE WORDS ARE A PERSON'S WHOLE ACCOUNT, so:
// - they are typed on the person's own screen, which does not show them. Never given with the command (a
//   shell keeps what it was given), never through a pipe (then they stand in a file or another program);
// - it refuses to run while a debugger can look into it;
// - what was worked out from them is overwritten once used. The line that was typed is let go of, which is
//   as far as Node goes: it cannot overwrite a text;
// - no internet is used and nothing is sent. The key file can be read by that person alone.
//
// Held by scripts/tests/wallet-key-out.test.js: the same known answer the app and the website were held to.
'use strict';

const crypto = require('crypto');
const { execFileSync } = require('child_process');
const fs = require('fs');
const os = require('os');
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
  return { secret, pair, address: base58(pub) };
}

/** Why this must not run now, in plain words, or null. */
function refuse(args, execArgs, env, input) {
  if (args.some((a) => a !== '--key')) return 'Never give the 24 words, or anything else, with the command: your terminal remembers it. Start this without them; it asks.';
  const looked = require('inspector').url() || [...execArgs, env.NODE_OPTIONS || ''].some((a) => /--(inspect|debug|cpu-prof|heap-prof|heapsnapshot|report)/.test(a));
  if (looked) return 'Another program can look into this one (a debugger or a recording is on). Start it without.';
  if (!input.isTTY) return 'The 24 words are only taken from your own keyboard, in a terminal window.';
  return null;
}

/** Asks lines on the terminal. `hide` shows nothing of what is typed or pasted. Nothing is kept as history. */
function terminal() {
  const readline = require('readline');
  const { Writable } = require('stream');
  let quiet = false;
  const output = new Writable({ write(chunk, enc, done) { if (!quiet) process.stdout.write(chunk, enc); done(); } });
  const rl = readline.createInterface({ input: process.stdin, output, terminal: true, historySize: 0 });
  const lines = rl[Symbol.asyncIterator]();
  return {
    say: (text) => console.log(text),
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

/** A new file that this person alone can read, made empty and closed to others before anything is in it. */
function ownFile(file) {
  fs.writeFileSync(file, '', { mode: 0o600, flag: 'wx' });
  if (process.platform !== 'win32') return;
  try {
    execFileSync('icacls', [file, '/inheritance:r', '/grant:r', `${os.userInfo().username}:F`], { stdio: 'ignore', windowsHide: true });
  } catch {
    fs.rmSync(file);
    throw new Error('Windows did not let the file be closed to other people, so nothing was written.');
  }
}

/** Step 1, and with `key` step 2. `folder` is where the key's file goes. */
async function main(term, { key, folder }) {
  term.say('Nobody from HumanityOS ever asks for your 24 words, and no website needs them for this.');
  term.say('This runs on your computer alone: no internet is used and nothing is sent.\n');
  const seed = seedFromWords(await term.ask('Your 24 words, in order, on one line (they are not shown): ', true));
  const wallet = await walletFromSeed(seed);
  seed.fill(0);
  try {
    term.say(`\nThe address of the old wallet:  ${wallet.address}`);
    if (!key) {
      term.say('Look it up on any Solana explorer. If nothing is in it, you are done.');
      term.say('If something is in it, step 2 writes its key to a file:  node scripts/wallet-key-out.js --key');
      return;
    }
    term.say('\nStep 2 writes its key to a file. Whoever gets that file has the coins.');
    if ((await term.ask('Write it? Type yes: ')).trim().toLowerCase() !== 'yes') return term.say('Nothing was written.');
    const file = path.join(folder, `old-wallet-key-${wallet.address.slice(0, 6)}.txt`);
    ownFile(file);
    fs.writeFileSync(file, [
      'WHOEVER HAS THIS FILE HAS THE COINS. Delete it as soon as the key is in your other wallet.', '',
      `Address: ${wallet.address}`, '',
      'The key as text, for "import a private key" in most Solana wallets:', base58(wallet.pair), '',
      'The same key as a list of numbers, for the Solana command line:', JSON.stringify([...wallet.pair]), '',
    ].join('\n'));
    term.say(`\nWritten, for you alone to read:  ${file}`);
    term.say('1. In a Solana wallet you trust, choose to import a private key and paste the text.');
    term.say('2. Delete the file now, and empty the bin.');
    term.say('3. Send everything to a fresh address of that wallet.');
  } finally { wallet.secret.fill(0); wallet.pair.fill(0); }
}

module.exports = { seedFromWords, walletFromSeed, base58, refuse, main };
if (require.main === module) {
  const args = process.argv.slice(2);
  const no = refuse(args, process.execArgv, process.env, process.stdin);
  if (no) { console.error(no); process.exit(1); }
  const term = terminal();
  main(term, { key: args.includes('--key'), folder: process.cwd() })
    .catch((e) => { console.error(`\n${e.code === 'EEXIST' ? 'The file is there already. Nothing was changed.' : e.message}`); process.exitCode = 1; })
    .finally(() => term.close());
}
