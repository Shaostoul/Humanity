// The website's Wallet run as in a browser, for its tests (wallet-payments-web.test.js,
// wallet-page-web.test.js): wallet.js and wallet-app.js as they are served, over a stand-in page and a
// stand-in server. No real network and no real money. HOS_WEB_DIR points it at another copy of web/.
'use strict';

const assert = require('node:assert');
const crypto = require('node:crypto');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { pathToFileURL } = require('url');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const SYSTEM = '1'.repeat(32);
const TOKENS = 'TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA';
const BLOCKHASH = 'CDK69dGcrdKp2LFhmeKGnCg3mFv6ZhpPLHvqqgQB5vGd'; // any 32 bytes
const SLOT = 120;
const LAST_BLOCK = 150;

let now = 0; // one clock for every page: it does not start again when one is opened again

/**
 * wallet.js in a browser's place, asking `server(door, ask, network)`. `kept` is what this browser
 * remembers: a second load with the same one is the page opened again. `kept.full` is a browser with no
 * room for more, and an answer `{ cutOff: true }` arrives without its end. The clock moves only when the
 * wallet waits, and by an answer's `took` (ms): a phone that slept until it came.
 */
function load(server, kept = {}) {
  const window = {};
  const asked = [];
  const ctx = {
    window, console: { warn() {} }, crypto: globalThis.crypto, TextEncoder, TextDecoder, atob, btoa, BigInt, Uint8Array, DataView,
    localStorage: { getItem: (k) => (k in kept ? kept[k] : null), setItem: (k, v) => { if (kept.full) throw new Error('QuotaExceededError'); kept[k] = String(v); }, removeItem: (k) => { delete kept[k]; } },
    setTimeout: (done, ms) => { now += ms; setImmediate(done); },
    Date: class extends Date { static now() { return now; } },
    fetch: async (url, init) => {
      if (url === '/api/server-info') return { ok: true, status: 200, json: async () => ({ features: { wallet_payments: true } }) };
      const door = url.replace('/api/v2/solana/', '');
      const { network, ask } = JSON.parse(init.body);
      asked.push(door + ' ' + (typeof ask === 'string' ? ask : Object.keys(ask)[0]));
      const said = await server(door, ask, network);
      now += said.took || 0;
      return { ok: !said.error, status: said.error ? 400 : 200, json: async () => { if (said.cutOff) throw new SyntaxError('Unexpected end of JSON input'); return said; } };
    },
  };
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, 'shared', 'wallet.js'), 'utf8'), ctx);
  return Object.assign(window.HosWallet, { asked });
}

async function myKey(W) {
  const { blake3 } = await import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  return W.walletKeyFromSeed(new Uint8Array(32).fill(7), blake3);
}

/** What a transaction says, read here from Solana's format alone. */
function read(W, base64) {
  const b = Buffer.from(base64, 'base64');
  let at = 0;
  const take = (n) => { assert.ok(at + n <= b.length, 'cut short'); at += n; return b.subarray(at - n, at); };
  assert.strictEqual(take(1)[0], 1, 'one signature');
  const signature = take(64);
  const message = b.subarray(at);
  const [signers, , readOnly] = take(3);
  const keys = Array.from({ length: take(1)[0] }, () => W.base58Encode(new Uint8Array(take(32))));
  const blockhash = W.base58Encode(new Uint8Array(take(32)));
  const steps = Array.from({ length: take(1)[0] }, () => {
    const program = keys[take(1)[0]];
    const accounts = [...take(take(1)[0])].map((i) => keys[i]);
    return { program, accounts, data: take(take(1)[0]) };
  });
  assert.strictEqual(at, b.length, 'nothing after the end');
  const changes = keys.slice(0, keys.length - readOnly);
  return { signature, message, signers, changes, blockhash, steps };
}

const signedBy = (wallet, t) => crypto.verify(null, t.message,
  crypto.createPublicKey({ key: { kty: 'OKP', crv: 'Ed25519', x: Buffer.from(wallet.publicKeyHex, 'hex').toString('base64url') }, format: 'jwk' }), t.signature);

/**
 * A server that passes payments on, and the Solana behind it. `how` says what differs from a payment
 * going well: `tried`, `send`, `sendDrops`, `follow(n)` (its answer to the nth look: a word, or the whole answer), and `there`
 * (address: the program that owns it; none is there otherwise).
 */
function solana(how = {}) {
  const seen = { tried: [], sent: [], looked: [], networks: [] };
  const server = async (door, ask, network) => {
    seen.networks.push(network);
    if (ask === 'start') return { result: { blockhash: BLOCKHASH, slot: SLOT, last_block: LAST_BLOCK } };
    if (ask.try) { seen.tried.push(ask.try.transaction); return { result: how.tried || { failed: null, logs: [] } }; }
    if (ask.send) {
      seen.sent.push(ask.send.transaction);
      if (how.sendDrops) throw new Error('the connection dropped');
      return how.send || { result: 'sent' };
    }
    if (ask.follow) {
      seen.looked.push(ask.follow);
      const end = how.follow ? how.follow(seen.looked.length) : 'confirmed';
      return typeof end === 'string' ? { result: end } : end;
    }
    if (ask.accounts) return { result: ask.accounts.addresses.map((a) => ((how.there || {})[a] ? { owner: how.there[a], data: '' } : null)) };
    if (ask.balance) return { result: 50e9 };
    if (ask.tokens) return { result: how.tokens || [] };
    if (ask.history) return how.history ? how.history() : { result: [] };
    throw new Error('asked ' + JSON.stringify(ask));
  };
  return { server, seen };
}

module.exports = { ROOT, WEB, SYSTEM, TOKENS, BLOCKHASH, SLOT, LAST_BLOCK, load, myKey, read, signedBy, solana };
