// The website's Wallet page, pressed as a person presses it (BUG-636): what the confirm box shows is
// what is sent, one payment is made at a time, and one whose end is not known is never lost sight of.
// Run: node --test scripts/tests/wallet-page-web.test.js
//
// The page (wallet-app.js) and the wallet under it (wallet.js) run as they are served, over a stand-in
// page and a stand-in server (wallet-harness.js). Seen red 2026-12-22 with each of 35 parts of the
// page's code taken out in turn: the form read again at Confirm, Confirm working twice, any press
// starting a payment, an unfinished payment not looked for, the checks on who is paid and how much,
// and the box saying nothing of the network or of an NFT's own address, or cutting an address off.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const H = require('./wallet-harness.js');

const USDC = 'EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v';
const FRIEND = '5tzFkiKscXHK5ZXCGbXZxdw7gTjjD1mBwuoFbhUvuAi9';
const OTHER = 'GJRs4FwHtemZ5ZE9x3FNvJ8TMwitKTh21yxdRPqn7npE';
/**
 * Wait for the thing itself, however long this machine takes. Every wait here was 20 ms until 2026-12-25, when GitHub's
 * took longer to sign a payment and a check of code that never touched the wallet failed.
 */
async function until(ready, what) {
  for (const from = Date.now(); !ready();) {
    if (Date.now() - from > 10000) throw new Error('never came: ' + what);
    await new Promise((done) => { setTimeout(done, 5); });
  }
}

/** The page opened on `server`, by somebody signed in; `kept` is what their browser remembers. */
async function open(server, kept, more) {
  const W = H.load(server, kept);
  const mine = await H.myKey(W);
  const signedIn = { as: mine }; // another tab may change it
  const els = {};
  const el = (id) => els[id] || (els[id] = {
    id, value: '', textContent: '', innerHTML: '', title: '', disabled: false, className: '', style: { display: '' }, dataset: {},
    classList: { on: new Set(), add(c) { this.on.add(c); }, remove(c) { this.on.delete(c); }, toggle() {}, contains(c) { return this.on.has(c); } },
    addEventListener() {}, replaceChildren() {}, appendChild() {}, scrollIntoView() {}, querySelector: (q) => el(id + ' ' + q),
  });
  let start;
  const window = Object.assign({
    HosWallet: Object.assign(W, { walletKeyFromSeed: async () => signedIn.as }), getPqRecoverySeed: async () => new Uint8Array(32),
    console: { log() {}, warn() {}, error() {} }, navigator: {}, setTimeout, Date, encodeURIComponent,
    document: { getElementById: el, querySelector: el, querySelectorAll: () => [], createElement: () => el('made'), addEventListener: (name, f) => { start = f; } },
    i18n: { t: (key, values) => key + (values ? ' ' + JSON.stringify(values) : ''), apply() {} },
    hosOn: { attr: () => '' }, hosArg: String, hosNum: String, holdConfirm: async () => true, prompt: () => null, hosNotice() {},
    qrcode: () => ({ addData() {}, make() {}, createDataURL: () => '' }),
  }, more);
  window.window = window; // what the page sets on it is a global, as in a browser
  vm.createContext(window);
  vm.runInContext(fs.readFileSync(path.join(H.WEB, 'pages', 'wallet-app.js'), 'utf8'), window);
  await start();
  await until(() => el('balance-sol').textContent, 'the balances');
  const fill = (to, amount, coin) => { el('send-to').value = to; el('send-amount').value = amount; el('send-token').value = coin; };
  return { W, el, fill, page: window, mine, signedIn, boxOpen: () => el('send-confirm-modal').classList.contains('open'), said: () => el('pay-status').innerHTML };
}

/** Who a payment pays, and how much of the coin's smallest part. */
function paid(W, sent) {
  const step = H.read(W, sent).steps.at(-1);
  return step.program === H.SYSTEM ? [step.accounts[1], step.data.readBigUInt64LE(4)] : [step.accounts[2], step.data.readBigUInt64LE(1)];
}

test('BUG-636: what the box shows is what is sent, whatever the form says by then', async () => {
  const { server, seen } = H.solana();
  let answer;
  const slow = async (door, ask, network) => {
    if (ask.accounts) await new Promise((done) => { answer = done; });
    return server(door, ask, network);
  };
  const p = await open(slow);
  p.fill(FRIEND, '5', 'SOL');
  const review = p.page.prepareSend();
  await until(() => answer, 'the question about the first');
  p.fill(OTHER, '7', 'USDC'); // changed while the server is asked about the first
  answer();
  await review;
  assert.ok(p.boxOpen());
  assert.deepStrictEqual([p.el('confirm-to').textContent, p.el('confirm-amount').textContent], [FRIEND, '5 SOL']);
  await p.page.confirmSend();
  assert.deepStrictEqual(seen.sent.map((t) => paid(p.W, t)), [[FRIEND, 5000000000n]]);
  assert.match(p.said(), /wallet\.tx_confirmed/);
});

test('BUG-636: one payment at a time: a second press on Review or Confirm changes nothing', async () => {
  const { server, seen } = H.solana({ there: { [FRIEND]: H.SYSTEM } });
  let end;
  const slow = async (door, ask, network) => {
    if (ask.follow) await new Promise((done) => { end = done; });
    return server(door, ask, network);
  };
  const p = await open(slow);
  p.fill(FRIEND, '1', 'SOL');
  const both = [p.page.prepareSend(), p.page.prepareSend()];
  assert.ok(p.el('btn-review-send').disabled && p.el('btn-send-nft').disabled);
  await Promise.all(both);
  assert.ok(!p.el('btn-review-send').disabled);
  const presses = [p.page.confirmSend(), p.page.confirmSend()];
  await until(() => /wallet\.tx_sent/.test(p.said()) && end, 'the word that it is sent');
  await p.page.prepareSend(); // while the first is on its way
  assert.ok(!p.boxOpen(), 'the box stays shut');
  assert.match(p.said(), /wallet\.tx_sent/, 'and what is said about the first stays');
  end();
  await Promise.all(presses);
  assert.strictEqual(seen.sent.length, 1);
  await p.page.confirmSend();
  assert.strictEqual(seen.sent.length, 1, 'a box that is shut confirms nothing');
});

test('BUG-636: a payment is looked over first: whose address, how much, and what it opens', async () => {
  const there = { [FRIEND]: H.SYSTEM, [USDC]: H.TOKENS };
  const tokens = [];
  const p = await open(H.solana({ there, tokens }).server);
  const review = async (to, amount, coin) => {
    p.fill(to, amount, coin);
    p.el('pay-status').innerHTML = '';
    p.page.closeSendModal();
    await p.page.prepareSend();
    return p.boxOpen() ? p.el('confirm-amount').textContent + (p.el('confirm-opens').style.display === '' ? ' opens' : '') : p.said().split(' ')[0];
  };
  assert.strictEqual(await review(USDC, '1', 'SOL'), 'wallet.not_a_wallet', "a coin's own address is nobody's");
  assert.strictEqual(await review(FRIEND, '1.0000000006', 'SOL'), 'wallet.amount_too_fine');
  assert.strictEqual(await review(FRIEND, '0', 'SOL'), 'wallet.need_amount');
  assert.strictEqual(await review(FRIEND, '51', 'SOL'), 'wallet.low_sol');
  assert.strictEqual(await review(FRIEND, '50', 'SOL'), 'wallet.low_sol', 'there is a fee to pay too');
  assert.strictEqual(await review(FRIEND, '1', 'USDC'), 'wallet.low_usdc');
  assert.strictEqual(await review(FRIEND, '1.50', 'SOL'), '1.5 SOL');
  tokens.push({ account: OTHER, units: '500000' }, { account: await p.W.tokenAccount(p.mine.address, USDC), units: '2000000' });
  p.fill(FRIEND, '1', 'SOL');
  await p.page.prepareSend();
  await p.page.confirmSend(); // the balance is read again after a payment
  await until(() => /^2\.5/.test(p.el('balance-usdc').textContent), 'the new balance');
  assert.strictEqual(await review(FRIEND, '3', 'USDC'), 'wallet.low_usdc');
  assert.strictEqual(await review(FRIEND, '1', 'USDC'), '1 USDC opens');
  assert.strictEqual(await review(FRIEND, '2.25', 'USDC'), 'wallet.usdc_elsewhere');
  there[await p.W.tokenAccount(FRIEND, USDC)] = H.TOKENS;
  assert.strictEqual(await review(FRIEND, '1', 'USDC'), '1 USDC');
});

test('BUG-636: the page opened on a payment whose end is not known looks for it, and sends nothing else', async () => {
  const kept = { hos_solana_network: 'devnet', hos_wallet_unfinished_devnet: JSON.stringify({ signature: 'before', slot: 120, last_block: 150 }) };
  const { server, seen } = H.solana({ follow: () => 'expired' });
  let end;
  const slow = async (door, ask, network) => {
    if (ask.follow) await new Promise((done) => { end = done; });
    return server(door, ask, network);
  };
  const p = await open(slow, kept);
  await until(() => /wallet\.tx_looking/.test(p.said()) && end, 'the word that it is looked for');
  p.fill(FRIEND, '1', 'SOL');
  await p.page.prepareSend();
  assert.ok(!p.boxOpen());
  end();
  await until(() => p.said().includes('solscan'), 'its end');
  assert.match(p.said(), /wallet\.tx_before wallet\.tx_expired.*solscan\.io\/tx\/before\?cluster=devnet/);
  await p.page.prepareSend();
  assert.ok(p.boxOpen(), 'now it can be paid again');

  // Another tab pays, while this one's box is open and then before it is: that payment is looked for,
  // and this one is not sent.
  for (const press of [p.page.confirmSend, p.page.prepareSend]) {
    kept.hos_wallet_unfinished_devnet = JSON.stringify({ signature: 'elsewhere', slot: 120, last_block: 150 });
    end = null;
    const pressed = press();
    await until(() => end, 'the question about the other one');
    end();
    await pressed;
    assert.match(p.said(), /wallet\.tx_before.*solscan\.io\/tx\/elsewhere\?/);
    assert.deepStrictEqual([seen.sent.length, p.boxOpen()], [0, false]);
  }
});

test('BUG-636: an NFT is sent to a person alone, and what it opens is said first', async () => {
  const { server, seen } = H.solana({ tokens: [{ mint: USDC, account: OTHER, units: '1', decimals: 0 }] });
  const asked = [];
  let agreed = () => true;
  const to = { is: USDC };
  const p = await open(async (door, ask, network) => (ask.accounts && ask.accounts.addresses[0] === USDC ? { result: [{ owner: H.TOKENS, data: '' }, null] } : server(door, ask, network)), { hos_solana_network: 'devnet' }, {
    prompt: () => to.is, holdConfirm: async (words) => { asked.push(words); return agreed(); },
  });
  p.page.switchTab('nfts');
  await until(() => p.el('nft-grid').innerHTML, 'the NFTs');
  p.page.showNFTDetail(0);
  await p.page.promptSendNFT();
  assert.deepStrictEqual([asked.length, seen.sent.length], [0, 0]);
  assert.match(p.said(), /wallet\.not_a_wallet/);
  to.is = FRIEND;
  p.page.showNFTDetail(0);
  p.el('nft-grid').innerHTML = '';
  await p.page.promptSendNFT();
  await until(() => p.el('nft-grid').innerHTML, 'the NFTs, asked for again once one is sent');
  assert.match(asked[0], /wallet\.send_nft_confirm.*wallet\.opens_nft_account/);
  assert.ok([USDC, FRIEND, p.mine.address].every((a) => asked[0].includes(a)), "its own address, theirs and this wallet's, whole");
  assert.match(asked[0], /wallet\.box_practice.*wallet\.network_devnet/);
  assert.deepStrictEqual(seen.sent.map((t) => paid(p.W, t)), [[await p.W.tokenAccount(FRIEND, USDC), 1n]]);
  assert.strictEqual(H.read(p.W, seen.sent[0]).steps.length, 2, 'the account it said it would open');
  assert.ok(!p.el('nft-detail-modal').classList.contains('open'));
  // Cancel means no.
  agreed = () => false;
  p.page.showNFTDetail(0);
  await p.page.promptSendNFT();
  assert.deepStrictEqual([asked.length, seen.sent.length], [2, 1]);
  // Somebody else signs in, in another tab, while the question stands.
  agreed = () => { p.signedIn.as = { ...p.mine, address: OTHER }; return true; };
  p.page.showNFTDetail(0);
  await p.page.promptSendNFT();
  assert.match(p.said(), /wallet\.other_wallet/);
  assert.strictEqual(seen.sent.length, 1);
  // With real money, that is said.
  const real = await open(server, {}, { prompt: () => FRIEND, holdConfirm: async (words) => { asked.push(words); return false; } });
  real.page.switchTab('nfts');
  await until(() => real.el('nft-grid').innerHTML, 'the NFTs');
  real.page.showNFTDetail(0);
  await real.page.promptSendNFT();
  assert.match(asked.at(-1), /wallet\.box_mainnet/);
});

test('BUG-636: what the box says of the network, the account it opens and the wallet it leaves is what is sent', async () => {
  // Practice coins: the box says so, and gives them no worth.
  const tokens = [];
  const there = {};
  const { server, seen } = H.solana({ there, tokens });
  const W = H.load(server, { hos_solana_network: 'devnet' });
  const usdc = W.usdc();
  tokens.push({ account: await W.tokenAccount((await H.myKey(W)).address, usdc), units: '900000000' });
  const p = await open(server, { hos_solana_network: 'devnet' });
  p.fill(FRIEND, '150', 'USDC');
  await p.page.prepareSend();
  assert.match(p.el('confirm-network').textContent, /wallet\.box_practice.*wallet\.network_devnet/);
  assert.strictEqual(p.el('confirm-usd').textContent, '-');
  assert.strictEqual(p.el('send-high-value-warn').style.display, 'none');
  assert.strictEqual(p.el('confirm-from').textContent, p.mine.address);

  // It said an account is opened. By now one is there, or the server says so: what was agreed is what is signed.
  assert.strictEqual(p.el('confirm-opens').style.display, '');
  there[await p.W.tokenAccount(FRIEND, usdc)] = H.TOKENS;
  await p.page.confirmSend();
  assert.strictEqual(H.read(p.W, seen.sent[0]).steps.length, 2);

  // And the other way round: it said nothing of an account, so none is opened.
  p.fill(FRIEND, '150', 'USDC');
  await p.page.prepareSend();
  assert.strictEqual(p.el('confirm-opens').style.display, 'none');
  delete there[await p.W.tokenAccount(FRIEND, usdc)];
  await p.page.confirmSend();
  assert.strictEqual(H.read(p.W, seen.sent[1]).steps.length, 1);

  // Somebody else signs in, in another tab, while the box is open.
  p.fill(FRIEND, '150', 'USDC');
  await p.page.prepareSend();
  p.signedIn.as = { ...p.mine, address: OTHER };
  await p.page.confirmSend();
  assert.match(p.said(), /wallet\.other_wallet/);
  assert.strictEqual(seen.sent.length, 2);

  // The same amount of real money is worth a warning.
  tokens.length = 0;
  tokens.push({ account: await H.load(server).tokenAccount(p.mine.address, USDC), units: '900000000' });
  const kept = {};
  const real = await open(server, kept);
  kept.hos_solana_network = 'devnet'; // picked in another tab: this page stays on what it says it is on
  real.fill(FRIEND, '150', 'USDC');
  await real.page.prepareSend();
  assert.match(real.el('confirm-network').textContent, /wallet\.box_mainnet/);
  assert.deepStrictEqual([real.el('confirm-usd').textContent, real.el('send-high-value-warn').style.display], ['$150.00', '']);
});

test('BUG-636: "nothing was sent" is never said of a payment that was', async () => {
  const kept = {};
  const { server, seen } = H.solana({ follow: (n) => (n < 3 ? { cutOff: true } : 'confirmed') });
  const p = await open(server, kept);
  p.fill(FRIEND, '1', 'SOL');
  await p.page.prepareSend();
  await p.page.confirmSend();
  assert.match(p.said(), /wallet\.tx_confirmed/, 'answers cut off on their way are no end');

  kept.full = true; // no room to keep track of one: it is not sent
  p.fill(FRIEND, '1', 'SOL');
  await p.page.prepareSend();
  await p.page.confirmSend();
  assert.match(p.said(), /wallet\.no_room/);
  assert.strictEqual(seen.sent.length, 1);

  kept.full = false;
  // Each end in its own words: "you can send it again" is for one that never can go through, and no other.
  for (const [end, words] of [['confirmed', 'tx_confirmed'], ['failed', 'tx_turned_down'], ['expired', 'tx_expired'], ['long_ago', 'tx_long_ago'], ['over', 'tx_long_ago'], ['waiting', 'tx_unknown']]) {
    kept.hos_wallet_unfinished_mainnet = JSON.stringify({ signature: 'old', slot: 1, last_block: 30 });
    const again = await open(H.solana({ follow: () => end }).server, kept);
    await until(() => again.said().includes('solscan'), 'its end');
    assert.match(again.said(), new RegExp('wallet\\.tx_before wallet\\.' + words + '.*solscan\\.io/tx/old"'));
  }
});

test('BUG-636: a server that could not be asked is not said to have refused', async () => {
  const W = { canPay: async () => { throw new Error('502'); } };
  const page = fs.readFileSync(path.join(H.WEB, 'pages', 'wallet-app.js'), 'utf8').replace(/\r\n/g, '\n');
  const from = page.indexOf('  async function showPayments() {');
  const off = { textContent: '', style: {} };
  await vm.runInNewContext('let canPay = false;\n' + page.slice(from, page.indexOf('\n  // ──', from)) + '\n;showPayments()',
    { HosWallet: W, i18n: { t: (k) => k }, document: { getElementById: (id) => (id === 'send-off' ? off : { style: {} }) } });
  assert.deepStrictEqual([off.textContent, off.style.display], ['wallet.pay_unasked', '']);
});

// Seen on a phone's screen on 2026-12-22: three addresses ran out of the box, their last letters cut off.
test('BUG-636: a whole address runs onto the next line in both boxes', () => {
  const read = (f) => fs.readFileSync(path.join(H.WEB, f), 'utf8');
  assert.match(read('shared/hold-confirm.js'), /'\.hold-confirm-msg\{[^']*overflow-wrap:anywhere/);
  assert.match(read('pages/wallet.html'), /\.modal-row \.value\{[^}]*overflow-wrap:anywhere/);
});

// Seen on the live site 2026-12-22: Solana took over 12 seconds, and the page said so with no way on.
test('BUG-672: a history that did not come, or came without some amounts, can be asked for again', async () => {
  const row = (read) => ({ signature: 'a', time: 1, failed: false, read, moved: null });
  const said = [{ error: 'solana_unreachable', message: 'slow' }, { result: [row(true), row(false)] }, { result: [row(true)] }];
  const at = await open(H.solana({ history: () => said.shift() }).server);
  const shows = () => [at.el('tx-again').style.display === '', at.el('tx-again-why').textContent, at.el('tx-loading').style.display];
  await until(() => at.el('tx-again-why').textContent, 'the word about the history'); // it can come after the balances
  assert.deepStrictEqual(shows(), [true, 'wallet.tx_load_failed', 'none']);
  await at.page.loadTransactions();
  assert.deepStrictEqual(shows(), [true, 'wallet.tx_some_unread', 'none']);
  assert.strictEqual(at.el('tx-list').innerHTML.split('</li>').length, 3, 'the rows are there meanwhile');
  await at.page.loadTransactions();
  assert.strictEqual(shows()[0], false, 'nothing is missing any more');
  const html = fs.readFileSync(path.join(H.WEB, 'pages', 'wallet.html'), 'utf8');
  assert.match(html, /<div id="tx-again"[^>]*>\s*<span id="tx-again-why"><\/span>\s*<button[^>]*data-on-click="loadTransactions\(\)"/);
});
