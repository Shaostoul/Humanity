// The website's Wallet: what it asks its server for, and the payments it makes (BUG-636).
// Run: node --test scripts/tests/wallet-payments-web.test.js
//
// No real network and no real money: the server is a stand-in (wallet-harness.js), and each payment is
// read back here with Node's Ed25519 and a reading of Solana's format that owes the page nothing.
// The addresses at the top were read from Solana itself. The payments it checks are kept in
// fixtures/wallet-payments.json, which the server's own test reads (src/relay/api_v2_solana_tests.rs),
// so the page and the server agree on what a payment is.
//
// Seen red 2026-12-22 with each of 50 parts of the wallet's code taken out in turn, among them: the
// curve check (the wrong account for a token), no place for a signature when a payment is tried ("cut
// short"), a lost answer called a failure, one cut off taken for an end, a payment there is no room to
// remember, or from another wallet than the one shown, "waiting" taken for an end, a payment not remembered or
// followed on another network, an amount finer than the coin goes, the real network asked for a practice
// one, a history of the wallet alone or without a direction, and a Max with commas or rounded up.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { ROOT, WEB, SYSTEM, TOKENS, BLOCKHASH, SLOT, LAST_BLOCK, load, myKey, read, signedBy, solana } = require('./wallet-harness.js');

const FIXTURE = path.join(__dirname, 'fixtures', 'wallet-payments.json');
const USDC = 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v';
const TOKEN_ACCOUNTS = 'ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL';
const NFT_NAMES = 'metaqbxxUerdq28cj1RbAWkYQm3ybzjb6a8bt518x1s';

// Exchanges' published wallets and where each keeps its USDC, as Solana's own records say
// (2026-12-22): found on a program address's second, first and fourth try. The old code only ever
// made the first.
const KEPT_AT = [
  ['5tzFkiKscXHK5ZXCGbXZxdw7gTjjD1mBwuoFbhUvuAi9', 'FzbcyEZ9m8xjtergWgWDq7mfPoHEbboBF791B6cTpzbq'],
  ['GJRs4FwHtemZ5ZE9x3FNvJ8TMwitKTh21yxdRPqn7npE', 'DeqZejBFrRwWraY4g4besYmibTY1QcV1Fcg6VfoEvn4T'],
  ['ASTyfSima4LLAdDgoFGkgqoKowG1LZFDr9fAQrg7iaJZ', 'EuRV2KdnifsWn6sjtGPPRdcJiUMuZXeE7ntLSb5yfcSo'],
];
// and where Metaplex keeps USDC's name
const USDC_NAME_AT = '5x38Kp4hvdomTCnCrAny4UtMUt5rQBdB6px2K1Ui45Wq';

const THEIRS = KEPT_AT[0][0];

/** What the page hands over after its box: this much SOL to a friend. */
const sol = (mine, parts) => ({ from: mine.address, to: THEIRS, coin: 'SOL', parts, opens: false });

test('BUG-636: tokens and names are looked for where Solana keeps them', async () => {
  const W = load();
  for (const [wallet, account] of KEPT_AT) {
    assert.strictEqual(await W.tokenAccount(wallet, USDC), account);
    assert.ok(W.isWallet(wallet), wallet + ' is a wallet');
    assert.ok(!W.isWallet(account), 'and where it keeps its USDC is not one');
  }
  const seeds = [new TextEncoder().encode('metadata'), W.base58Decode(NFT_NAMES), W.base58Decode(USDC)];
  assert.strictEqual(await W.programAddress(seeds, NFT_NAMES), USDC_NAME_AT);
  assert.strictEqual(W.base58Decode(SYSTEM).length, 32);
  assert.ok(!W.isWallet('not an address') && !W.isWallet(THEIRS + 'x'));
});

test('BUG-636: a payment is tried, signed, sent as it was signed, and seen through', async () => {
  const kept = {};
  for (const kind of ['sol', 'token', 'token_new_account']) {
    const { server, seen } = solana();
    const W = load(server);
    const mine = await myKey(W);
    const onItsWay = [];
    const it = kind === 'sol' ? sol(mine, W.partsOf('0.29', 'SOL'))
      : { from: mine.address, to: THEIRS, coin: 'USDC', parts: W.partsOf('1.15', 'USDC'), opens: kind === 'token_new_account' };
    const paid = await W.send(it, mine, (s) => onItsWay.push(s));
    // What the box showed is what is signed: nothing about it is asked again, so no answer can change it.
    assert.deepStrictEqual(W.asked, ['pay start', 'pay try', 'pay send', 'read follow']);

    assert.strictEqual(seen.tried.length, 1);
    assert.ok(read(W, seen.tried[0]).signature.every((b) => b === 0), 'tried with an empty place for the signature');
    assert.strictEqual(seen.sent.length, 1);
    const t = read(W, seen.sent[0]);
    assert.ok(signedBy(mine, t), 'signed by this wallet');
    assert.ok(t.message.equals(read(W, seen.tried[0]).message), 'what was sent is what was tried');
    assert.strictEqual(paid.signature, W.base58Encode(new Uint8Array(t.signature)));
    assert.deepStrictEqual([paid.end, onItsWay], ['confirmed', [paid.signature]]);
    assert.deepStrictEqual([t.signers, t.blockhash], [1, BLOCKHASH]);

    const pay = t.steps.at(-1);
    if (kind === 'sol') {
      assert.deepStrictEqual([t.steps.length, pay.program, pay.accounts], [1, SYSTEM, [mine.address, THEIRS]]);
      assert.deepStrictEqual([pay.data.readUInt32LE(0), pay.data.readBigUInt64LE(4)], [2, 290000000n]);
      assert.deepStrictEqual(t.changes, [mine.address, THEIRS]);
    } else {
      const [from, to] = [await W.tokenAccount(mine.address, USDC), KEPT_AT[0][1]];
      assert.deepStrictEqual([pay.program, pay.accounts], [TOKENS, [from, USDC, to, mine.address]]);
      assert.deepStrictEqual([pay.data[0], pay.data.readBigUInt64LE(1), pay.data[9]], [12, 1150000n, 6]);
      assert.deepStrictEqual([...t.changes].sort(), [mine.address, from, to].sort());
      assert.strictEqual(t.steps.length, kind === 'token' ? 1 : 2);
      if (kind === 'token_new_account') {
        const open = t.steps[0];
        assert.deepStrictEqual([open.program, open.accounts, [...open.data]], [TOKEN_ACCOUNTS, [mine.address, to, THEIRS, USDC, SYSTEM, TOKENS], [1]]);
      }
    }
    kept[kind] = seen.sent[0];
  }
  // An NFT is a token there is one of.
  const { server, seen } = solana();
  const W = load(server);
  const mine = await myKey(W);
  assert.strictEqual((await W.send({ from: mine.address, to: THEIRS, nft: USDC, opens: false }, mine)).end, 'confirmed');
  const [nft] = read(W, seen.sent[0]).steps;
  assert.deepStrictEqual([nft.accounts, nft.data.readBigUInt64LE(1), nft.data[9]], [[await W.tokenAccount(mine.address, USDC), USDC, KEPT_AT[0][1], mine.address], 1n, 0]);

  // The server's test reads these. HOS_WRITE_FIXTURE=1 writes them after a change that is meant.
  if (process.env.HOS_WRITE_FIXTURE) fs.writeFileSync(FIXTURE, JSON.stringify(kept, null, 1) + '\n');
  assert.deepStrictEqual(kept, JSON.parse(fs.readFileSync(FIXTURE, 'utf8')));
});

test('BUG-636: it says what became of a payment, and never "nothing was sent" when it may have been', async () => {
  const pay = async (how) => {
    const { server, seen } = solana(how);
    const W = load(server);
    const mine = await myKey(W);
    const said = await W.send(sol(mine, 1n), mine).then((p) => p.end, (e) => 'nothing sent: ' + e.message);
    // It is remembered only for as long as its end is not known.
    assert.strictEqual(!!W.unfinished(), said === 'unknown', said);
    return [said, seen.sent.length];
  };
  assert.deepStrictEqual(await pay({ tried: { failed: { InstructionError: [0, { Custom: 1 }] }, logs: ['x', 'Transfer: insufficient lamports 5, need 9'] } }),
    ['nothing sent: Transfer: insufficient lamports 5, need 9', 0], 'refused when tried: not signed, not sent');
  assert.deepStrictEqual(await pay({ send: { error: 'solana_refused', message: 'Blockhash not found' } }), ['nothing sent: Blockhash not found', 1]);
  assert.deepStrictEqual(await pay({ send: { error: 'feature_disabled', message: 'off' } }), ['nothing sent: off', 1]);
  assert.deepStrictEqual(await pay({ send: { error: 'bad_question', message: 'not one' } }), ['nothing sent: not one', 1]);
  assert.deepStrictEqual(await pay({ send: { error: 'solana_refused', message: 'This transaction has already been processed' } }), ['confirmed', 1]);
  // The answer was lost, the payment was not.
  assert.deepStrictEqual(await pay({ sendDrops: true }), ['confirmed', 1]);
  assert.deepStrictEqual(await pay({ send: { error: 'solana_unreachable', message: 'Solana did not answer.' }, follow: (n) => (n > 3 ? 'confirmed' : 'waiting') }), ['confirmed', 1]);
  assert.deepStrictEqual(await pay({ follow: () => 'waiting' }), ['unknown', 1], 'seen, never confirmed');
  assert.deepStrictEqual(await pay({ follow: () => 'failed' }), ['failed', 1]);
  assert.deepStrictEqual(await pay({ follow: () => 'expired' }), ['expired', 1], 'its last block passed without it');
  assert.deepStrictEqual(await pay({ follow: () => 'long_ago' }), ['long_ago', 1]);
  // "over": it is asked again, and a server that never can say does not hold up the next one for ever.
  assert.deepStrictEqual(await pay({ follow: (n) => (n > 1 ? 'confirmed' : 'over') }), ['confirmed', 1]);
  assert.deepStrictEqual(await pay({ follow: () => 'over' }), ['long_ago', 1]);
  // Nor is a payment let go on a few such answers, or on many at once: a phone asleep uses up the time
  // with nobody looking, and the next look may say that it went through.
  const asleep = (word) => ({ ...(word ? { result: word } : { cutOff: true }), took: 200000 });
  assert.deepStrictEqual(await pay({ follow: (n) => (n === 1 ? asleep('over') : 'confirmed') }), ['unknown', 1], 'one');
  assert.deepStrictEqual(await pay({ follow: (n) => (n < 4 ? 'over' : asleep('over')) }), ['unknown', 1], 'four');
  assert.deepStrictEqual(await pay({ follow: (n) => (n < 40 ? 'over' : 'confirmed') }), ['confirmed', 1], 'for less than two minutes');
  assert.deepStrictEqual(await pay({ follow: (n) => (n < 9 ? 'over' : asleep()) }), ['unknown', 1], 'eight at once, and then no answer');
  assert.deepStrictEqual(await pay({ follow: () => { throw new Error('no answer'); } }), ['unknown', 1]);
  // An answer cut off on its way, or one the page does not know, says nothing about the payment.
  assert.deepStrictEqual(await pay({ send: { cutOff: true } }), ['confirmed', 1]);
  assert.deepStrictEqual(await pay({ follow: (n) => (n > 1 ? 'confirmed' : { cutOff: true }) }), ['confirmed', 1]);
  assert.deepStrictEqual(await pay({ follow: () => 'something new' }), ['unknown', 1]);
  await assert.rejects(load(async () => ({ cutOff: true })).getSOLBalance(THEIRS), /the rest was lost/, 'nor about a balance');
  // Nor does a page that trips over saying "sent".
  const W = load(solana().server);
  const mine = await myKey(W);
  assert.strictEqual((await W.send(sol(mine, 1n), mine, () => { throw new Error('the page'); })).end, 'confirmed');
});

test('BUG-636: nothing is sent from another wallet than the one shown, or that could not be kept track of', async () => {
  const { server, seen } = solana();
  const kept = { full: true };
  const W = load(server, kept);
  const mine = await myKey(W);
  await assert.rejects(W.send({ ...sol(mine, 1n), from: THEIRS }, mine), { code: 'other_wallet' });
  assert.deepStrictEqual(W.asked, [], 'nothing was even asked');
  await assert.rejects(W.send(sol(mine, 1n), mine), { code: 'not_kept' });
  assert.deepStrictEqual([seen.sent.length, W.unfinished()], [0, null]);
  kept.full = false;
  assert.strictEqual((await W.send(sol(mine, 1n), mine)).end, 'confirmed', 'and with room again, it goes');
});

test('BUG-636: a payment is not lost sight of when the page is closed on it', async () => {
  const kept = { hos_solana_network: 'devnet' };
  const { server, seen } = solana({ follow: (n) => (n > 60 ? 'confirmed' : 'waiting') });
  const W = load(server, kept);
  const mine = await myKey(W);
  const paid = await W.send(sol(mine, 1n), mine);
  assert.strictEqual(paid.end, 'unknown');
  await assert.rejects(W.send(sol(mine, 1n), mine), /Another payment is still on its way/);
  assert.strictEqual(seen.sent.length, 1, 'nothing else is sent before its end is known');

  // Opened again with another network picked: a payment nobody can account for there holds up none here.
  kept.hos_solana_network = 'mainnet';
  const real = load(solana().server, kept);
  assert.strictEqual(real.unfinished(), null);
  assert.strictEqual((await real.send(sol(mine, 1n), mine)).end, 'confirmed');

  // And back on the network it was made on, it is looked for.
  kept.hos_solana_network = 'devnet';
  const again = load(server, kept);
  seen.networks.length = 0;
  assert.deepStrictEqual({ ...again.unfinished() }, { signature: paid.signature, slot: SLOT, last_block: LAST_BLOCK });
  assert.strictEqual((await again.seeThrough(again.unfinished())).end, 'confirmed');
  assert.deepStrictEqual([...new Set(seen.networks)], ['devnet']);
  assert.deepStrictEqual({ ...seen.looked.at(-1) }, { signature: paid.signature, slot: SLOT, last_block: LAST_BLOCK });
  assert.strictEqual(again.unfinished(), null);

  // Two tabs: this one learns the end of the first when the other is on to its next, which stays.
  kept.hos_wallet_unfinished_devnet = JSON.stringify({ signature: 'next', slot: 170, last_block: 200 });
  await again.seeThrough({ signature: paid.signature, last_block: LAST_BLOCK });
  assert.strictEqual(again.unfinished().signature, 'next');
  const twice = (n) => (n < 3 ? 'over' : { cutOff: true, took: 200000 });
  await load(solana({ follow: twice }).server, kept).seeThrough({ signature: paid.signature, last_block: LAST_BLOCK });
  assert.strictEqual(again.unfinished().signature, 'next');
  delete kept.hos_wallet_unfinished_devnet; // and that one's end is known too
  await load(solana({ follow: twice }).server, kept).seeThrough({ signature: paid.signature, last_block: LAST_BLOCK });
  assert.deepStrictEqual(kept, { hos_solana_network: 'devnet' }, 'nothing is brought back');

  // A server that cannot look back, and a phone that locks after two looks: they add up over its visits.
  const locks = {};
  const visits = [];
  while (visits.length < 3) {
    const s = solana({ follow: twice });
    const visit = load(s.server, locks);
    const end = visits.length ? await visit.seeThrough(visit.unfinished()) : await visit.send(sol(mine, 1n), mine);
    visits.push([end.end, s.seen.looked.length]);
  }
  assert.deepStrictEqual(visits, [['unknown', 3], ['unknown', 3], ['long_ago', 1]], 'the fifth');
  assert.deepStrictEqual(locks, {});
  // The first of them was heard while this computer's clock was a year ahead.
  const ahead = { hos_wallet_unfinished_mainnet: JSON.stringify({ signature: paid.signature, slot: SLOT, last_block: LAST_BLOCK, over: 1, over_since: 3.2e10 }) };
  const back = load(solana({ follow: () => 'over' }).server, ahead);
  assert.strictEqual((await back.seeThrough(back.unfinished())).end, 'long_ago');

  // The browser's copy is cleared while the page is open: the page still knows.
  const cleared = {};
  let looks = 0;
  const open = load(solana({ follow: () => { delete cleared.hos_wallet_unfinished_mainnet; looks += 1; return looks > 60 ? 'confirmed' : 'waiting'; } }).server, cleared);
  const lost = await open.send(sol(mine, 1n), mine);
  assert.deepStrictEqual([lost.end, open.unfinished().signature], ['unknown', lost.signature]);
  await assert.rejects(open.send(sol(mine, 1n), mine), /Another payment is still on its way/);
  await open.seeThrough(open.unfinished());
  assert.strictEqual(open.unfinished(), null);
});

test('BUG-636: an amount is what was typed, to the last part of a coin, or it is refused', () => {
  const W = load();
  const typed = (t, coin) => { const p = W.partsOf(t, coin); return p === null ? null : [p, W.amountOf(p, coin)]; };
  for (const [t, coin, want] of [
    ['0.29', 'SOL', [290000000n, '0.29']], ['.5', 'SOL', [500000000n, '0.5']], [' 100 ', 'USDC', [100000000n, '100']],
    ['1.1000000000000', 'USDC', [1100000n, '1.1']], ['0.000000001', 'SOL', [1n, '0.000000001']],
    ['123456789.123456789', 'SOL', [123456789123456789n, '123456789.123456789']], // more digits than a JavaScript number keeps
    ['18446744073.709551615', 'SOL', [18446744073709551615n, '18446744073.709551615']], ['18446744073.709551616', 'SOL', null],
    ['1.0000000006', 'SOL', null], ['0.0000001', 'USDC', null], ['1e3', 'SOL', null], ['1,5', 'SOL', null], ['-1', 'SOL', null], ['.', 'SOL', null], ['', 'SOL', null],
  ]) assert.deepStrictEqual(typed(t, coin), want, JSON.stringify(t) + ' ' + coin);
});

test('BUG-636: only a person can be paid, and their first token opens an account for it', async () => {
  const at = KEPT_AT[0][1];
  for (const [there, want] of [
    [{}, { person: true, opens: true }], // nobody has paid them yet
    [{ [THEIRS]: SYSTEM, [at]: TOKENS }, { person: true, opens: false }],
    [{ [THEIRS]: SYSTEM, [at]: SYSTEM }, { person: true, opens: true }], // somebody put a little SOL there
    [{ [THEIRS]: TOKENS }, { person: false, opens: true }], // USDC's own address is one of these
  ]) assert.deepStrictEqual({ ...await load(solana({ there }).server).payee(THEIRS, USDC) }, want, JSON.stringify(there));
  assert.strictEqual((await load(solana().server).payee(THEIRS)).opens, false, 'SOL opens nothing');
});

test('BUG-636: the history asks about the wallet and about where it keeps its USDC', async () => {
  const heard = [];
  await load(async (door, ask) => { heard.push(ask.history); return { result: [] }; }).getTransactionHistory(THEIRS);
  assert.deepStrictEqual(heard.map((h) => ({ ...h })), [{ address: THEIRS, token_account: KEPT_AT[0][1] }]);
});

test('BUG-636: the name somebody gave an NFT cannot turn the address after it around', async () => {
  const name = 'Cat\u202e\u2066 7\u200b\u0000\u0000';
  const bytes = new TextEncoder().encode(name);
  const record = Buffer.concat([Buffer.alloc(65), Buffer.from([bytes.length, 0, 0, 0]), Buffer.from(bytes), Buffer.alloc(9)]);
  const { server } = solana({ tokens: [{ mint: USDC, units: '1', decimals: 0 }] });
  const W = load(async (door, ask, network) => (ask.accounts ? { result: [{ owner: NFT_NAMES, data: record.toString('base64') }] } : server(door, ask, network)));
  assert.deepStrictEqual([...await W.getNFTs(THEIRS)].map((n) => n.name), ['Cat 7']);
});

test('BUG-636: USDC in a second account counts, and is not offered to send', async () => {
  const tokens = [{ account: KEPT_AT[0][1], units: '1500000' }, { account: KEPT_AT[1][1], units: '2000000' }];
  assert.deepStrictEqual({ ...await load(solana({ tokens }).server).getUSDCBalance(THEIRS) }, { all: 3.5, send: 1.5 });
});

test('BUG-636: the network picked in Settings is the one asked, with its own USDC', async () => {
  const heard = [];
  const server = async (door, ask, network) => { heard.push([network, ask.tokens && ask.tokens.mint]); return { result: ask.tokens ? [] : 5e9 }; };
  for (const [picked, network] of [[null, 'mainnet'], ['mainnet', 'mainnet'], ['devnet', 'devnet'], ['custom', 'mainnet']]) {
    const kept = { hos_solana_network: picked };
    const W = load(server, kept);
    kept.hos_solana_network = 'testnet'; // picked in another tab: this page stays on what it says it is on
    assert.strictEqual(await W.getSOLBalance(THEIRS), 5);
    assert.strictEqual(heard.pop()[0], network);
    assert.strictEqual((await W.getUSDCBalance(THEIRS)).all, 0);
    assert.deepStrictEqual(heard.pop(), [network, network === 'mainnet' ? USDC : '4zMMC9srt5Ri5X14GAgXhaHii3GnPAEERYPJgZJDncDU']);
  }
  const W = load(server, { hos_solana_network: 'testnet' });
  assert.strictEqual((await W.getUSDCBalance(THEIRS)).all, 0, 'testnet has none, so nothing is asked');
  assert.strictEqual(await W.getSOLPrice(), 0, 'and practice coins have no price');
  assert.strictEqual(W.asked.length, 0);
});

/** One function of the page, on its own. */
function ofPage(from, to, ctx) {
  const page = fs.readFileSync(path.join(WEB, 'pages', 'wallet-app.js'), 'utf8').replace(/\r\n/g, '\n');
  const a = page.indexOf(from);
  assert.ok(a >= 0, 'the page has ' + from);
  return vm.runInNewContext(page.slice(a, page.indexOf(to, a)) + '\n;' + ctx.get, ctx);
}

test('BUG-636: the history says sent or received, how much and with whom', async () => {
  const rows = [
    { signature: 'a', time: 1, failed: false, read: true, moved: { mint: null, units: '-500000000', decimals: 9, other: THEIRS } },
    { signature: 'b', time: 1, failed: false, read: true, moved: { mint: USDC, units: '1500000', decimals: 6, other: THEIRS } },
    { signature: 'c', time: null, failed: true, read: true, moved: null },
    { signature: 'd', time: 1, failed: false, read: true, moved: null },
    { signature: 'e', time: 1, failed: false, read: false, moved: null }, // its amount did not come in time (BUG-672)
  ];
  const W = load(async () => ({ result: rows }));
  const list = { innerHTML: '', style: {} };
  const draw = ofPage('  function renderTransactionList(txs) {', '\n  // ── Send ──', {
    get: 'renderTransactionList', document: { getElementById: () => list }, HosWallet: W, i18n: { t: (k) => k, apply() {} },
    escapeHtml: String, formatTime: () => 'then', formatAmount: (n) => String(n), encodeURIComponent,
  });
  draw(await W.getTransactionHistory(THEIRS));
  const said = list.innerHTML.split('</li>').slice(0, -1).map((r) => [...r.matchAll(/<span class="tx-(dir|amount|addr)[^>]*>([^<]*)</g)].map((m) => m[2]));
  const them = THEIRS.slice(0, 6) + '...' + THEIRS.slice(-4);
  assert.deepStrictEqual(said, [
    ['wallet.sent', them, '0.5 SOL'], ['wallet.received', them, '1.5 USDC'], ['wallet.tx_row_failed', '-', ''], ['wallet.tx_other', '-', ''],
    ['wallet.tx_unread', '-', ''],
  ]);
});

test('BUG-636: Max fills in a number the box takes, never more than there is', () => {
  const plain = ofPage('  function plainAmount(val, decimals) {', '\n  function formatUSD', { get: 'plainAmount' });
  assert.deepStrictEqual([plain(1234.567891239, 6), plain(12.5, 9), plain(1000, 6), plain(0, 9), plain(0.29, 9)], ['1234.567891', '12.5', '1000', '0', '0.29']);
});
