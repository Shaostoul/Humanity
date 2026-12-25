/**
 * HumanityOS, Solana Wallet Module
 *
 * Pure vanilla JS, zero npm dependencies: Web Crypto, fetch() to this page's own server, which
 * asks Solana (docs/design/wallet.md), and the vendored noble bundle's BLAKE3 for the wallet key.
 * The wallet key is an Ed25519 key DERIVED from the identity's 32-byte seed under its
 * own label (walletKeyFromSeed below), never the seed itself (2026-11-19).
 *
 * Load order: self-contained; pages get the seed from /shared/pq-relay-auth.js
 * (getPqRecoverySeed) and pass it to walletKeyFromSeed.
 * Usage: <script src="/shared/wallet.js"></script>
 *
 * All public API exposed via window.HosWallet.
 */
(function() {
  'use strict';

  // ── Base58 ──────────────────────────────────────────────────────────────────
  // Bitcoin/Solana alphabet (no 0, O, I, l to avoid ambiguity)

  var BASE58_ALPHABET = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';
  var BASE58_MAP = {};
  for (var i = 0; i < 58; i++) BASE58_MAP[BASE58_ALPHABET[i]] = BigInt(i);

  /** Encode a Uint8Array to a base58 string. */
  function base58Encode(bytes) {
    if (!bytes || bytes.length === 0) return '';

    // Count leading zeros, each becomes a '1' in base58
    var leadingZeros = 0;
    while (leadingZeros < bytes.length && bytes[leadingZeros] === 0) leadingZeros++;

    // Convert bytes to a BigInt
    var num = BigInt(0);
    for (var i = 0; i < bytes.length; i++) {
      num = num * BigInt(256) + BigInt(bytes[i]);
    }

    // Convert BigInt to base58 digits
    var chars = [];
    while (num > BigInt(0)) {
      var remainder = num % BigInt(58);
      num = num / BigInt(58);
      chars.unshift(BASE58_ALPHABET[Number(remainder)]);
    }

    // Prepend '1' for each leading zero byte
    for (var j = 0; j < leadingZeros; j++) chars.unshift('1');

    return chars.join('');
  }

  /** Decode a base58 string to a Uint8Array. */
  function base58Decode(str) {
    if (!str || str.length === 0) return new Uint8Array(0);

    // Count leading '1's, each becomes a 0x00 byte
    var leadingOnes = 0;
    while (leadingOnes < str.length && str[leadingOnes] === '1') leadingOnes++;

    // Convert base58 string to BigInt
    var num = BigInt(0);
    for (var i = 0; i < str.length; i++) {
      var val = BASE58_MAP[str[i]];
      if (val === undefined) throw new Error('Invalid base58 character: ' + str[i]);
      num = num * BigInt(58) + val;
    }

    // Convert BigInt to bytes: none for a string of 1s alone (Solana's System Program is 32 of them)
    var hexStr = num === BigInt(0) ? '' : num.toString(16);
    if (hexStr.length % 2) hexStr = '0' + hexStr;
    var byteLen = hexStr.length / 2;
    var result = new Uint8Array(leadingOnes + byteLen);
    // Leading zeros are already 0 in Uint8Array
    for (var j = 0; j < byteLen; j++) {
      result[leadingOnes + j] = parseInt(hexStr.substr(j * 2, 2), 16);
    }

    return result;
  }

  // ── Hex Utilities ───────────────────────────────────────────────────────────
  // Local copies so wallet.js is self-contained (crypto.js also defines these)

  function hexToBytes(hex) {
    var bytes = new Uint8Array(hex.length / 2);
    for (var i = 0; i < hex.length; i += 2) bytes[i / 2] = parseInt(hex.substr(i, 2), 16);
    return bytes;
  }

  function bytesToHex(bytes) {
    return Array.from(bytes).map(function(b) { return b.toString(16).padStart(2, '0'); }).join('');
  }

  // ── The Wallet Key (2026-11-19, the PQC review's item 2) ────────────────────
  // The identity's root secret is the 32 bytes the recovery phrase writes down (the "seed").
  // Every key is derived from it under its own BLAKE3 derive_key label, and none IS it: the
  // Dilithium3 chat identity (hum/dilithium3/v1, /chat/pq.js), the Kyber768 message key
  // (hum/kyber768/v1) and this wallet's Ed25519 key (hum/ed25519-wallet/v1). Until 2026-11-19
  // the seed itself was the wallet key, so a wallet key exported to any wallet tool handed over
  // the whole identity and every past private message
  // (docs/reference/research/2026-11-16-pqc-review/). The desktop app derives the same key
  // (src/net/identity.rs wallet_secret_from_seed); scripts/tests/wallet-key-web.test.js and the
  // Rust test wallet_key_known_answer_for_the_frozen_phrase pin the same values for one seed.
  // This changed every wallet address; nothing carries an old one over (no funds were held).

  var WALLET_KEY_DOMAIN = 'hum/ed25519-wallet/v1';
  var NOBLE_BUNDLE_URL = '/shared/vendor/noble-pq.bundle.js';
  // The standard 48-byte PKCS8 around a 32-byte Ed25519 private key (what WebCrypto imports).
  var ED25519_PKCS8_PREFIX = [0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06,
                              0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20];

  /** BLAKE3 from the same-origin vendored bundle (the one the chat's PQ identity uses). */
  async function loadBlake3() {
    var m = await import(NOBLE_BUNDLE_URL);
    if (!m || !m.blake3) throw new Error('The vendored BLAKE3 did not load');
    return m.blake3;
  }

  /**
   * The wallet's 32-byte Ed25519 private key for an identity seed:
   * BLAKE3 derive_key("hum/ed25519-wallet/v1", seed). One way: it gives nothing back about the
   * seed. `blake3` may be passed in (the tests do); otherwise the vendored bundle is loaded.
   */
  async function walletSecretFromSeed(seed32, blake3) {
    if (!seed32 || seed32.length !== 32) throw new Error('The identity seed must be 32 bytes');
    var b3 = blake3 || await loadBlake3();
    return b3.create({ context: new TextEncoder().encode(WALLET_KEY_DOMAIN), dkLen: 32 })
      .update(seed32)
      .digest();
  }

  /**
   * The wallet's key from an identity seed: { privateKey, publicKey } (WebCrypto Ed25519
   * CryptoKeys), publicKeyHex and address (the Solana address). This object is what
   * send() takes as its `wallet` argument. Needs WebCrypto
   * Ed25519 (Chrome 137, Firefox 129, Safari 17 and later); throws without it.
   */
  async function walletKeyFromSeed(seed32, blake3) {
    var secret = await walletSecretFromSeed(seed32, blake3);
    var pkcs8 = new Uint8Array(48);
    pkcs8.set(ED25519_PKCS8_PREFIX, 0);
    pkcs8.set(secret, 16);
    var privateKey = await crypto.subtle.importKey('pkcs8', pkcs8, 'Ed25519', true, ['sign']);
    var jwk = await crypto.subtle.exportKey('jwk', privateKey);
    if (!jwk.x) throw new Error('The wallet key has no public half');
    var pub = Uint8Array.from(atob(jwk.x.replace(/-/g, '+').replace(/_/g, '/')), function(c) { return c.charCodeAt(0); });
    var publicKey = await crypto.subtle.importKey('raw', pub, 'Ed25519', true, ['verify']);
    return { privateKey: privateKey, publicKey: publicKey, publicKeyHex: bytesToHex(pub), address: base58Encode(pub) };
  }

  /**
   * The wallet key in the 64-byte form Solana wallet tools import ([private 32 | public 32]).
   * This is the wallet's own key, derived above: it exposes the wallet and nothing else.
   */
  async function exportSolanaKeypair(seed32, blake3) {
    var secret = await walletSecretFromSeed(seed32, blake3);
    var wallet = await walletKeyFromSeed(seed32, blake3);
    var out = new Uint8Array(64);
    out.set(secret, 0);
    out.set(hexToBytes(wallet.publicKeyHex), 32);
    return out;
  }

  // ── Asking Solana ───────────────────────────────────────────────────────────
  // This page's own server asks Solana for it (src/relay/api_v2_solana.rs): Solana's public servers
  // refuse every browser (BUG-636). `read` answers a fixed list of questions. `pay` passes on a
  // payment signed here, on a server whose owner turned that on (canPay).

  // The network picked in Settings, as it was when this page opened: the real one, or one of the two
  // for practice. Kept for as long as the page is open: what the page says about the network, what
  // it shows and where it pays must be the same one, whatever another tab changes meanwhile.
  var NETWORK = (function() {
    var picked = localStorage.getItem('hos_solana_network');
    return picked === 'devnet' || picked === 'testnet' ? picked : 'mainnet';
  })();
  function network() { return NETWORK; }

  /** An Error with a word for what went wrong, its `code`. */
  function trouble(code, message) { return Object.assign(new Error(message), { code: code }); }

  /** One question; its answer, or an Error whose `code` is the server's word for what went wrong. */
  async function askServer(door, ask) {
    var res = await fetch('/api/v2/solana/' + door, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ network: NETWORK, ask: ask })
    });
    // An answer that cannot be read (cut off on its way) is no answer, whatever its number says.
    var said = await res.json().catch(function() { return null; }) || {};
    if (res.ok && 'result' in said) return said.result;
    throw trouble(said.error || '', said.message || 'The server answered ' + res.status + (res.ok ? ', and the rest was lost' : ''));
  }

  /** Whether this server passes payments on. */
  async function canPay() {
    var res = await fetch('/api/server-info');
    if (!res.ok) throw new Error('The server answered ' + res.status);
    var info = await res.json();
    return !!(info.features && info.features.wallet_payments === true);
  }

  // ── What a wallet holds ─────────────────────────────────────────────────────

  var SYSTEM_PROGRAM = '11111111111111111111111111111111';
  var TOKEN_PROGRAM = 'TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA';
  var TOKEN_ACCOUNT_PROGRAM = 'ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL';
  var NFT_NAMES_PROGRAM = 'metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s';

  // USDC's address on each network (Circle's own; it has none on testnet).
  var USDC = {
    mainnet: 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v',
    devnet: '4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU',
    testnet: null
  };
  var USDC_DECIMALS = 6;

  /** What to call a coin: SOL has no address of its own, and an unknown one shows its own. */
  function coinName(mint) {
    if (!mint || mint === 'So11111111111111111111111111111111111111112') return 'SOL';
    if (mint === USDC[NETWORK]) return 'USDC';
    if (mint === 'Es9vMFrzaCERmJfrF4H2FYD4KCoNkY11McCe8BenwNYB') return 'USDT';
    return mint.slice(0, 4) + '...' + mint.slice(-4);
  }

  /** Get SOL balance in SOL (not lamports). */
  async function getSOLBalance(address) {
    return await askServer('read', { balance: { address: address } }) / 1e9;
  }

  /**
   * The USDC a wallet has: `all` of it, and what it can `send` from here. The two differ for the few
   * wallets another program gave a second account for it: a payment leaves from the usual one.
   */
  async function getUSDCBalance(address) {
    var mint = USDC[NETWORK];
    if (!mint) return { all: 0, send: 0 };
    var usual = await tokenAccount(address, mint);
    var held = await askServer('read', { tokens: { address: address, mint: mint } });
    var sum = function(some) {
      return some.reduce(function(so, t) { return so + Number(t.units); }, 0) / Math.pow(10, USDC_DECIMALS);
    };
    return { all: sum(held), send: sum(held.filter(function(t) { return t.account === usual; })) };
  }

  /**
   * The newest transactions, each with what it moved for this wallet: `amount` is below nothing for
   * what left it, and null when it moved nothing here or its contents did not come (`read` is false then).
   */
  async function getTransactionHistory(address) {
    // USDC paid into an account that is already there is listed under that account alone.
    var usdc = USDC[NETWORK] ? await tokenAccount(address, USDC[NETWORK]) : null;
    var rows = await askServer('read', { history: { address: address, token_account: usdc } });
    return rows.map(function(r) {
      return {
        signature: r.signature,
        timestamp: r.time ? new Date(r.time * 1000) : null,
        failed: r.failed,
        read: r.read,
        amount: r.moved ? Number(r.moved.units) / Math.pow(10, r.moved.decimals) : null,
        token: r.moved ? coinName(r.moved.mint) : '',
        other: r.moved ? r.moved.other : null
      };
    });
  }

  // ── Price Data ──────────────────────────────────────────────────────────────

  var _priceCache = { sol: 0, timestamp: 0 };

  /** SOL's price in USD (asked for at most every 5 minutes); 0 when unknown, and on a practice
   *  network, whose coins are worth nothing. */
  async function getSOLPrice() {
    if (NETWORK !== 'mainnet') return 0;
    if (Date.now() - _priceCache.timestamp < 300000 && _priceCache.sol > 0) return _priceCache.sol;
    try {
      var res = await fetch('https://api.coingecko.com/api/v3/simple/price?ids=solana&vs_currencies=usd');
      var data = await res.json();
      _priceCache.sol = data.solana.usd;
      _priceCache.timestamp = Date.now();
      return _priceCache.sol;
    } catch (e) {
      console.warn('HosWallet: price fetch failed:', e);
      return _priceCache.sol || 0;
    }
  }

  // ── Addresses ───────────────────────────────────────────────────────────────

  function addressBytes(address) {
    var bytes = base58Decode(address);
    if (bytes.length !== 32) throw new Error('Not a Solana address: ' + address);
    return bytes;
  }

  // Ed25519's field and its curve's constant.
  var FIELD = (1n << 255n) - 19n;
  var CURVE_D = 37095705934669439343138083508754565189542113879843219016388785533085940283555n;

  function power(base, exponent) {
    var out = 1n;
    for (base %= FIELD; exponent > 0n; exponent >>= 1n) {
      if (exponent & 1n) out = out * base % FIELD;
      base = base * base % FIELD;
    }
    return out;
  }

  /**
   * Whether 32 bytes are a point on Ed25519's curve, which every key is. The addresses Solana's
   * programs use are chosen NOT to be, so that nobody holds a key to one. The point (x, y) is on it
   * when x^2 = (y^2 - 1) / (d y^2 + 1) has a root.
   */
  function isOnCurve(bytes) {
    var y = 0n;
    for (var i = 31; i >= 0; i--) y = (y << 8n) | BigInt(bytes[i]);
    y &= (1n << 255n) - 1n; // the top bit says which of the two roots x is
    var yy = y * y % FIELD;
    return power((yy + FIELD - 1n) * (CURVE_D * yy + 1n), (FIELD - 1n) / 2n) !== FIELD - 1n;
  }

  /** Whether an address is one a key can exist for. Money sent to any other is as good as lost. */
  function isWallet(address) {
    try { return isOnCurve(addressBytes(address)); } catch (e) { return false; }
  }

  /** The address a program keeps something at: the first of its 256 tries that is off the curve. */
  async function programAddress(seeds, program) {
    for (var bump = 255; bump >= 0; bump--) {
      var bytes = [];
      seeds.forEach(function(s) { bytes.push.apply(bytes, Array.from(s)); });
      bytes.push(bump);
      bytes.push.apply(bytes, Array.from(addressBytes(program)));
      bytes.push.apply(bytes, Array.from(new TextEncoder().encode('ProgramDerivedAddress')));
      var hash = new Uint8Array(await crypto.subtle.digest('SHA-256', new Uint8Array(bytes)));
      if (!isOnCurve(hash)) return base58Encode(hash);
    }
    throw new Error('No address for these seeds');
  }

  /** Where a wallet keeps one kind of token. */
  function tokenAccount(owner, mint) {
    return programAddress([addressBytes(owner), addressBytes(TOKEN_PROGRAM), addressBytes(mint)], TOKEN_ACCOUNT_PROGRAM);
  }

  /**
   * Who is about to be paid, as Solana has it now. `person` is false for an address that belongs to a
   * program (a coin's own address, an account that holds tokens): money sent there would be lost.
   * An address nobody has paid yet is not on Solana at all, and may well be a person's.
   * `opens`: paying them the token `mint` opens their account for it first, which costs the payer about
   * 0.002 SOL, once. Anybody can put a little SOL at that place, which does not open it.
   */
  async function payee(address, mint) {
    var places = mint ? [address, await tokenAccount(address, mint)] : [address];
    var there = await askServer('read', { accounts: { addresses: places } });
    return {
      person: !there[0] || there[0].owner === SYSTEM_PROGRAM,
      opens: !!mint && !(there[1] && there[1].owner === TOKEN_PROGRAM)
    };
  }

  // ── Amounts ─────────────────────────────────────────────────────────────────
  // A payment is made in a coin's smallest part, a whole number: 1 SOL is 1,000,000,000 of them.

  var DECIMALS = { SOL: 9, USDC: USDC_DECIMALS };

  /** An amount as a person types it, in the coin's smallest part; null when it is not one: not a
   *  number, finer than the coin goes, or more than Solana can count. */
  function partsOf(typed, coin) {
    var m = /^(\d*)(?:\.(\d*?)0*)?$/.exec(String(typed).trim());
    var fine = (m && m[2]) || '';
    if (!m || !/\d/.test(typed) || fine.length > DECIMALS[coin]) return null;
    var parts = BigInt(m[1] + fine.padEnd(DECIMALS[coin], '0'));
    return parts < (1n << 64n) ? parts : null;
  }

  /** And back: exactly the amount those parts are. */
  function amountOf(parts, coin) {
    var digits = String(parts).padStart(DECIMALS[coin] + 1, '0');
    return (digits.slice(0, -DECIMALS[coin]) + '.' + digits.slice(-DECIMALS[coin])).replace(/\.?0+$/, '');
  }

  // ── Making a payment ────────────────────────────────────────────────────────

  /** A whole number as 8 bytes, the lowest first. */
  function u64(value) {
    var out = [];
    for (var v = BigInt(value), i = 0; i < 8; i++, v >>= 8n) out.push(Number(v & 255n));
    return out;
  }

  function solStep(from, to, lamports) {
    return { program: SYSTEM_PROGRAM, data: [2, 0, 0, 0].concat(u64(lamports)),
             accounts: [{ key: from, signs: true, changes: true }, { key: to, changes: true }] };
  }

  /** Open `owner`'s account for a token, paid for by `payer`; nothing happens when it is there. */
  function openAccountStep(payer, account, owner, mint) {
    return { program: TOKEN_ACCOUNT_PROGRAM, data: [1],
             accounts: [{ key: payer, signs: true, changes: true }, { key: account, changes: true }, { key: owner },
                        { key: mint }, { key: SYSTEM_PROGRAM }, { key: TOKEN_PROGRAM }] };
  }

  /** Move a token. Solana checks that both accounts hold this mint, with these decimals. */
  function tokenStep(fromAccount, toAccount, owner, mint, units, decimals) {
    return { program: TOKEN_PROGRAM, data: [12].concat(u64(units), [decimals]),
             accounts: [{ key: fromAccount, changes: true }, { key: mint }, { key: toAccount, changes: true },
                        { key: owner, signs: true }] };
  }

  /**
   * The bytes a payment's one signer signs: which accounts it touches, a blockhash that makes it valid for
   * about a minute, and its steps. Solana wants the accounts that change before those only read, the
   * payer first. Every count here is far under 128, so each is one byte.
   */
  function paymentMessage(payer, blockhash, steps) {
    var keys = [{ key: payer, signs: true, changes: true }];
    var add = function(a) {
      var known = keys.find(function(k) { return k.key === a.key; });
      if (known) known.changes = known.changes || a.changes;
      else keys.push({ key: a.key, changes: !!a.changes });
    };
    steps.forEach(function(s) { s.accounts.forEach(add); });
    steps.forEach(function(s) { add({ key: s.program }); });
    keys = keys.filter(function(k) { return k.changes; }).concat(keys.filter(function(k) { return !k.changes; }));
    var at = function(key) { return keys.findIndex(function(k) { return k.key === key; }); };

    var out = [1, 0, keys.filter(function(k) { return !k.changes; }).length, keys.length];
    keys.forEach(function(k) { out.push.apply(out, Array.from(addressBytes(k.key))); });
    out.push.apply(out, Array.from(addressBytes(blockhash)));
    out.push(steps.length);
    steps.forEach(function(s) {
      out.push(at(s.program), s.accounts.length);
      s.accounts.forEach(function(a) { out.push(at(a.key)); });
      out.push(s.data.length);
      out.push.apply(out, s.data);
    });
    return new Uint8Array(out);
  }

  /** A transaction as it travels: how many signatures, the signature, the message, in base64. */
  function wire(signature, message) {
    return btoa(String.fromCharCode.apply(null, [1].concat(Array.from(signature), Array.from(message))));
  }

  /**
   * Make a payment, let Solana try it, sign it, send it and see it through. `wallet` is the key from
   * walletKeyFromSeed, never the chat identity. `sent` is called with its signature once it is on
   * its way. Throws only when nothing was sent; otherwise what seeThrough says.
   */
  async function pay(steps, wallet, sent) {
    var start = await askServer('pay', 'start');
    var message = paymentMessage(wallet.address, start.blockhash, steps);
    // Tried with an empty signature where the real one goes: without that place Solana cannot read
    // the transaction at all (BUG-636, part 3).
    var tried = await askServer('pay', { 'try': { transaction: wire(new Uint8Array(64), message) } });
    if (tried.failed) throw new Error(whyNot(tried));

    var bytes = new Uint8Array(await crypto.subtle.sign('Ed25519', wallet.privateKey, message));
    var signature = base58Encode(bytes);
    var payment = { signature: signature, slot: start.slot, last_block: start.last_block };
    if (unfinished()) throw new Error('Another payment is still on its way'); // another tab's, just now
    if (!remember(payment)) throw trouble('not_kept', 'This browser is out of room');
    try {
      await askServer('pay', { send: { transaction: wire(bytes, message) } });
    } catch (e) {
      // Only a plain no means it was not sent. After anything else (the connection dropped, the
      // server gave up waiting) it may be on its way, so it is looked for by its signature.
      var no = e.code === 'solana_refused' || e.code === 'bad_question' || e.code === 'feature_disabled';
      if (no && !/already been processed/i.test(e.message)) {
        forget(payment);
        throw e;
      }
    }
    // From here on it may be on its way, so nothing below may throw: that would read as "nothing was sent".
    try { if (sent) sent(signature); } catch (e) { console.warn('Wallet:', e); }
    return seeThrough(payment);
  }

  /** Solana's reason for not taking a payment, from its log where that says more. */
  function whyNot(tried) {
    var line = (tried.logs || []).filter(function(l) { return /insufficient|error/i.test(l); })[0];
    return line || (typeof tried.failed === 'string' ? tried.failed : JSON.stringify(tried.failed));
  }

  var ENDS = ['confirmed', 'failed', 'expired', 'long_ago'];
  var LOOK_EVERY_MS = 3000;
  var LOOK_FOR_MS = 150000; // well past the 150 blocks a payment is good for: about half a minute on 2026-12-22
  var OVER_ENOUGH = 5;
  var OVER_FOR_MS = 120000;

  /**
   * Follow a payment until its end is known: { signature, end }. The server says which, and how it
   * can be sure (src/relay/api_v2_solana.rs, follow):
   *   'confirmed'  it went through.
   *   'failed'     Solana took it and then refused it: only the fee is gone.
   *   'expired'    it can no longer go through, so it is safe to pay again.
   *   'long_ago'   it is over, but from before that server's memory: it cannot say how it ended.
   *   'unknown'    nobody could say. Paying again now could pay twice, so it stays remembered.
   *
   * The server may also say "over": it is over, but looking back failed just now. The next look often
   * can say, so one is never enough: the one that is OVER_ENOUGH or later, and OVER_FOR_MS or more after
   * the first, is 'long_ago' too. Without that, a server that cannot look back at all would hold up every
   * payment here for good. Time alone is not enough either, because a phone asleep uses it up unasked.
   */
  async function seeThrough(payment) {
    var until = Date.now() + LOOK_FOR_MS;
    do {
      await new Promise(function(done) { setTimeout(done, LOOK_EVERY_MS); });
      try {
        var ask = { follow: { signature: payment.signature, slot: payment.slot, last_block: payment.last_block } };
        var end = await askServer('read', ask);
        if (ENDS.indexOf(end) >= 0) {
          forget(payment);
          return { signature: payment.signature, end: end };
        }
        if (end === 'over' && overForGood(payment)) {
          forget(payment);
          return { signature: payment.signature, end: 'long_ago' };
        }
      } catch (e) { /* no answer this time: look again */ }
    } while (Date.now() < until);
    return { signature: payment.signature, end: 'unknown' };
  }

  /**
   * One more look said "over": whether that is enough of them, for long enough. They are counted with
   * the payment this browser keeps, so that a phone whose screen locks after half a minute gets there too.
   */
  function overForGood(payment) {
    payment.over = (payment.over || 0) + 1;
    payment.over_since = Math.min(payment.over_since || Infinity, Date.now()); // a clock may be set back
    var there = kept(); // another tab may be done with it, and on to the next
    if (there && there.signature === payment.signature) {
      try { localStorage.setItem(UNFINISHED, JSON.stringify(payment)); } catch (e) { /* out of room: counted in this page alone */ }
    }
    return payment.over >= OVER_ENOUGH && Date.now() - payment.over_since >= OVER_FOR_MS;
  }

  // A payment whose end is not known yet, kept in this browser: closing or reloading the page must
  // not lose sight of it, and nothing else is paid, in any tab, until it is known. One for each network,
  // so that a practice payment nobody can account for holds up no real one.
  var UNFINISHED = 'hos_wallet_unfinished_' + NETWORK;
  var mine = null; // and here, for when the browser's own copy is cleared under an open page

  /** Whether it is kept, by reading it back: a payment this browser has no room for is not sent, since
   *  once out of sight it could be paid twice. */
  function remember(payment) {
    try { localStorage.setItem(UNFINISHED, JSON.stringify(payment)); } catch (e) { /* out of room */ }
    var there = kept();
    if (!there || there.signature !== payment.signature) return false;
    mine = payment;
    return true;
  }

  /** Its end is known. Another tab may have seen that first and be on to the next one, which stays. */
  function forget(payment) {
    var there = kept();
    if (there && there.signature === payment.signature) localStorage.removeItem(UNFINISHED);
    if (mine && mine.signature === payment.signature) mine = null;
  }

  /** The payment whose end is not known yet, or null. */
  function unfinished() { return kept() || mine; }

  function kept() {
    try {
      var payment = JSON.parse(localStorage.getItem(UNFINISHED));
      return payment && payment.signature && payment.slot && payment.last_block ? payment : null;
    } catch (e) { return null; }
  }

  /**
   * Send what a person looked over, and only that: `it` is what the box showed them, and the server is
   * asked about none of it again.
   *   from, to   the two wallets' addresses.
   *   coin       'SOL' or 'USDC', with `parts` of it (partsOf); or `nft`, the address of an NFT.
   *   opens      whether it also opens their account for the token (payee). Where that turns out wrong,
   *              Solana refuses the payment when it is tried, and nothing is sent.
   * `wallet` signs, so it has to be the one in `from`: another tab may have changed who is signed in.
   * See seeThrough() for what comes back.
   */
  async function send(it, wallet, sent) {
    if (wallet.address !== it.from) throw trouble('other_wallet', 'Another wallet is open in this browser now');
    if (it.coin === 'SOL') return pay([solStep(it.from, it.to, it.parts)], wallet, sent);
    var mint = it.nft || USDC[NETWORK];
    if (!mint) throw new Error('There is no USDC on this network');
    var to = await tokenAccount(it.to, mint);
    var steps = it.opens ? [openAccountStep(it.from, to, it.to, mint)] : [];
    steps.push(tokenStep(await tokenAccount(it.from, mint), to, it.from, mint, it.nft ? 1 : it.parts, it.nft ? 0 : USDC_DECIMALS));
    return pay(steps, wallet, sent);
  }

  // ── Staking ─────────────────────────────────────────────────────────────────
  // What is staked and with whom, read only: staking itself is not built (BUG-619).

  /** The validators, the lowest commission first. */
  async function getValidators() {
    var all = await askServer('read', 'validators');
    return all.map(function(v) {
      return { votePubkey: v.vote, commission: v.commission, activatedStake: v.lamports };
    }).sort(function(a, b) { return a.commission - b.commission; });
  }

  /** Get all stake accounts owned by an address. */
  async function getStakeAccounts(address) {
    var all = await askServer('read', { stakes: { address: address } });
    return all.map(function(s) {
      return { pubkey: s.account, lamports: s.lamports, status: s.state, votePubkey: s.validator };
    });
  }

  // ── NFT Support ─────────────────────────────────────────────────────────────

  /**
   * The NFTs an address holds: tokens there is one of, that cannot be divided, with the names their
   * makers wrote on Solana. Their pictures are on other sites, which this site's pages do not contact.
   */
  async function getNFTs(address) {
    var held = await askServer('read', { tokens: { address: address } });
    var mints = held.filter(function(t) { return t.decimals === 0 && t.units === '1'; }).map(function(t) { return t.mint; });
    var out = [];
    for (var i = 0; i < mints.length; i += 100) { // Solana answers about 100 accounts at a time
      var some = mints.slice(i, i + 100);
      var places = await Promise.all(some.map(function(mint) {
        return programAddress([new TextEncoder().encode('metadata'), addressBytes(NFT_NAMES_PROGRAM), addressBytes(mint)], NFT_NAMES_PROGRAM);
      }));
      var accounts = await askServer('read', { accounts: { addresses: places } });
      some.forEach(function(mint, n) { out.push({ mint: mint, name: accounts[n] ? nftName(accounts[n].data) : '' }); });
    }
    return out;
  }

  /** The name in a Metaplex record: a kind (1 byte), two addresses (64), the name's length (4), the name. */
  function nftName(base64) {
    var data = Uint8Array.from(atob(base64), function(c) { return c.charCodeAt(0); });
    if (data.length < 69) return '';
    var length = new DataView(data.buffer).getUint32(65, true);
    // Whoever made it chose the name: without what cannot be seen, above all the marks that turn the
    // reading direction, which would write the address after it in the confirm box backwards.
    return new TextDecoder().decode(data.slice(69, 69 + length)).replace(/[\p{Cc}\p{Cf}\p{Co}\p{Zl}\p{Zp}]/gu, '').trim();
  }

  // ── Public API ──────────────────────────────────────────────────────────────

  window.HosWallet = {
    // The wallet key, derived from the identity seed under its own label
    WALLET_KEY_DOMAIN: WALLET_KEY_DOMAIN,
    walletSecretFromSeed: walletSecretFromSeed,
    walletKeyFromSeed: walletKeyFromSeed,
    exportSolanaKeypair: exportSolanaKeypair,

    // What a wallet holds and did
    network: network,
    getSOLBalance: getSOLBalance,
    getUSDCBalance: getUSDCBalance,
    getSOLPrice: getSOLPrice,
    getTransactionHistory: getTransactionHistory,

    // Payments
    canPay: canPay,
    isWallet: isWallet,
    payee: payee,
    usdc: function() { return USDC[NETWORK]; },
    partsOf: partsOf,
    amountOf: amountOf,
    unfinished: unfinished,
    seeThrough: seeThrough,
    send: send,

    // Staking
    getValidators: getValidators,
    getStakeAccounts: getStakeAccounts,

    // NFTs
    getNFTs: getNFTs,

    // Utilities
    programAddress: programAddress,
    tokenAccount: tokenAccount,
    base58Encode: base58Encode,
    base58Decode: base58Decode
  };

})();
