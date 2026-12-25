/**
 * Wallet Dashboard, page logic for wallet.html
 *
 * Depends on window.HosWallet (from wallet.js) for all blockchain calls.
 * The wallet key is derived from the identity seed under its own label
 * (getWalletKey below, HosWallet.walletKeyFromSeed), never read back from storage.
 *
 * Words come from data/i18n/en.json by key (i18n.t, loaded by wallet.html before
 * this file); markup built here carries data-i18n-tip and is passed through
 * i18n.apply so each control gets its plain-language hint.
 */
(function () {
  'use strict';

  // ── State ──

  let solAddress = '';
  let currentTab = 'overview';
  let canPay = false; // whether this server passes payments on (showPayments)
  let cachedBalances = null;
  let balanceCacheTime = 0;
  const BALANCE_CACHE_MS = 30000;
  let cachedPrice = null;
  let priceCacheTime = 0;
  const PRICE_CACHE_MS = 60000;
  let validators = [];
  let stakeAccounts = [];
  let ownedNFTs = [];
  let selectedNFT = null;
  let busy = false;    // a payment is being looked over, or is on its way (oneAtATime)
  let coinInstead = ''; // the coin that the checked address holds some of
  let coinExample = null; // what the checker opens on, { coin, line } (CoinFacts.example)
  let coinAsked = '';   // the coin being read now
  let coinTold = null;  // what came of the last one, { report } or { why }
  let coinReadAt = 0;   // when the coin shown was last asked about, by this computer's clock
  let coinTimer = 0;    // the wait until it is asked about again
  let reviewed = null; // the payment the confirm box shows, { to, parts, coin }: what Confirm sends

  // ── Initialization ──

  document.addEventListener('DOMContentLoaded', init);

  async function init() {
    document.getElementById('coin-form').addEventListener('submit', function (event) {
      event.preventDefault();
      checkCoin();
    });
    document.getElementById('coin-instead').addEventListener('click', function () {
      document.getElementById('coin-address').value = coinInstead;
      checkCoin();
    });
    document.getElementById('coin-another').addEventListener('click', anotherCoin);
    var box = document.getElementById('coin-address');
    var entering = false;
    // The press that enters the box selects the whole address, so a paste replaces it. The next one puts the
    // caret where it is pressed, as in any box, and what was dragged over stays the selection.
    box.addEventListener('pointerdown', function () { entering = document.activeElement !== box; });
    box.addEventListener('click', function () {
      if (entering && box.selectionStart === box.selectionEnd) box.select();
      entering = false;
    });
    box.addEventListener('input', showExample);
    document.addEventListener('visibilitychange', keepFresh);

    // Check that HosWallet is available
    if (!window.HosWallet) {
      console.warn('wallet.js not loaded, HosWallet unavailable');
      document.getElementById('wallet-no-identity').style.display = '';
      document.getElementById('wallet-no-identity').querySelector('h2').textContent = i18n.t('wallet.module_loading');
      document.getElementById('wallet-no-identity').querySelector('p').textContent =
        i18n.t('wallet.module_missing');
      document.getElementById('wallet-main').style.display = 'none';
      switchTab('check');
      return;
    }

    // The wallet's own key, derived from the identity seed under its own label (2026-11-19):
    // never the seed itself, and never a public key read back from storage.
    try {
      var wallet = await getWalletKey();
      solAddress = wallet ? wallet.address : '';
    } catch (e) {
      console.error('Failed to derive the wallet key:', e);
      solAddress = '';
    }

    if (!solAddress) {
      document.getElementById('wallet-no-identity').style.display = '';
      document.getElementById('wallet-main').style.display = 'none';
      switchTab('check'); // the one part that needs no wallet
      return;
    }

    document.getElementById('wallet-no-identity').style.display = 'none';
    document.getElementById('wallet-main').style.display = '';

    // Display address
    document.getElementById('sol-address').textContent = solAddress;
    document.getElementById('receive-address').textContent = solAddress;

    // Generate QR codes
    generateQR('address-qr', solAddress);
    generateQR('receive-qr', solAddress);

    // Load data
    showNetwork();
    showPayments();
    if (HosWallet.unfinished()) oneAtATime(payAndSay); // from before this page was opened
    loadBalances();
    loadTransactions();
  }

  /** Say so when this is a practice network, picked in Settings. */
  function showNetwork() {
    var names = { devnet: 'wallet.network_devnet', testnet: 'wallet.network_testnet' };
    var name = names[HosWallet.network()];
    var el = document.getElementById('wallet-practice');
    el.style.display = name ? '' : 'none';
    if (name) el.textContent = i18n.t('wallet.practice_network', { network: i18n.t(name) });
    // The box a payment is confirmed in says it too: it covers that line.
    document.getElementById('confirm-network').textContent = i18n.t(name ? 'wallet.box_practice' : 'wallet.box_mainnet', { network: name && i18n.t(name) });
  }

  /** The Send form on a server that passes payments on; the reason in its place on one that does not. */
  async function showPayments() {
    try {
      canPay = await HosWallet.canPay();
    } catch (e) {
      document.getElementById('send-off').textContent = i18n.t('wallet.pay_unasked');
    }
    document.getElementById('send-form-panel').style.display = canPay ? '' : 'none';
    document.getElementById('send-off').style.display = canPay ? 'none' : '';
  }

  // ── Tab Management ──

  window.switchTab = function (tab) {
    currentTab = tab;
    document.querySelectorAll('.wallet-tab').forEach(function (btn) {
      btn.classList.toggle('active', btn.dataset.tab === tab);
    });
    document.querySelectorAll('.tab-panel').forEach(function (panel) {
      panel.classList.toggle('active', panel.id === 'tab-' + tab);
    });

    // Lazy-load tab data
    if (tab === 'stake') {
      loadValidators();
      loadStakeAccounts();
    } else if (tab === 'nfts') {
      loadNFTs();
    } else if (tab === 'overview') {
      loadBalances();
    } else if (tab === 'check') {
      openChecker();
    }
  };

  // ── Checking a coin (web/shared/coin-facts.js) ──

  /**
   * The checker opens on an example, a coin named in the server's data. The operator, 2026-12-23: "I figure
   * we default to me and explaining what people are looking at. Then they can click to search a new CA and
   * the data for the CA comes up." Its facts are asked for when the tab is opened, never before, and
   * whatever the person put in the box stays, whichever tab they come back from.
   */
  async function openChecker() {
    if (!coinExample) {
      coinExample = await CoinFacts.example();
      if (!coinExample) return; // asked for again the next time the tab is opened
      var line = document.getElementById('coin-line');
      line.setAttribute('data-i18n', coinExample.line); // for a change of language
      line.textContent = i18n.t(coinExample.line);
    }
    var box = document.getElementById('coin-address');
    if (!coinAsked && !coinTold && !box.value.trim()) box.value = coinExample.coin;
    // Asked again when it did not come the last time.
    if (showExample() && !coinAsked && !(coinTold && coinTold.report)) checkCoin();
    keepFresh();
  }

  /** Say that the coin in the box is the example while it is, and tell whether it is. */
  function showExample() {
    var is = !!(coinExample && coinExample.coin) && document.getElementById('coin-address').value.trim() === coinExample.coin;
    document.getElementById('coin-example').style.display = is ? '' : 'none';
    return is;
  }

  /** Empty the box, ready for another address. The answers stay until that one is checked. */
  function anotherCoin() {
    var box = document.getElementById('coin-address');
    box.value = '';
    showExample();
    if (coinTold && coinTold.why) { // it was about the address that is gone
      coinTold = null;
      document.getElementById('coin-why').textContent = '';
    }
    box.focus();
  }

  /** Ask this server what the blockchain says about the coin in the box, and show it or why not. */
  async function checkCoin() {
    var address = document.getElementById('coin-address').value.trim();
    var why = document.getElementById('coin-why');
    // The one being read is not asked about twice. Another one is, and the first is let go.
    if (coinAsked && coinAsked === address) return;
    coinAsked = address;
    coinTold = null;
    showExample();
    document.getElementById('coin-told').style.display = 'none';
    why.textContent = i18n.t('coin_check.checking');
    var got = await CoinFacts.ask(address);
    if (coinAsked !== address) return;
    coinAsked = '';
    coinTold = got;
    why.textContent = got.why ? i18n.t(got.why) : '';
    if (got.why) return;
    document.getElementById('coin-example-told').style.display = coinExample && coinExample.coin === address ? '' : 'none';
    showCoin(got.report);
    coinInstead = got.report.instead || '';
    document.getElementById('coin-instead').style.display = coinInstead ? '' : 'none';
    document.getElementById('coin-told').style.display = '';
  }

  /** Draw what was read, and see to it that it is read again. */
  function showCoin(report) {
    CoinFacts.draw(document.getElementById('coin-report'), report);
    document.getElementById('coin-fresh').textContent = i18n.t('coin_check.kept_fresh');
    coinReadAt = Date.now();
    keepFresh();
  }

  /**
   * Read the coin shown again a minute after it was last read, while somebody can see it: not on another tab of
   * this page, and not while the page is hidden. Its server keeps what it read for a minute too, so however
   * many people look, Solana is asked once. What does not come is said, and the older answers stay with the
   * time they carry.
   */
  function keepFresh() {
    clearTimeout(coinTimer);
    if (!coinTold || !coinTold.report || document.hidden || currentTab !== 'check') return;
    var left = coinReadAt + 60000 - Date.now();
    if (left > 0) { coinTimer = setTimeout(keepFresh, left); return; }
    var shown = coinTold.report;
    coinReadAt = Date.now();
    CoinFacts.ask(shown.address).then(function (got) {
      if (!coinTold || coinTold.report !== shown) return; // another coin was asked about since
      if (!got.report) {
        document.getElementById('coin-fresh').textContent = i18n.t('coin_check.not_fresh', { time: new Date(shown.read_at).toLocaleString() });
        return keepFresh();
      }
      coinTold = got;
      showCoin(got.report);
    });
  }

  // ── Warning Banner ──

  window.dismissWarning = function () {
    var el = document.getElementById('wallet-warning');
    if (el) el.style.display = 'none';
  };

  // ── Address & QR ──

  window.copyAddress = function () {
    if (!solAddress) return;
    navigator.clipboard.writeText(solAddress).then(function () {
      // Show feedback on all copy buttons
      document.querySelectorAll('.copy-btn').forEach(function (btn) {
        var orig = btn.textContent;
        btn.textContent = i18n.t('wallet.copied');
        btn.style.color = 'var(--success)';
        btn.style.borderColor = 'var(--success)';
        setTimeout(function () {
          btn.textContent = orig;
          btn.style.color = '';
          btn.style.borderColor = '';
        }, 1500);
      });
    }).catch(function () {
      // Fallback: select text
      var el = document.getElementById('sol-address');
      if (el) {
        var range = document.createRange();
        range.selectNodeContents(el);
        var sel = window.getSelection();
        sel.removeAllRanges();
        sel.addRange(range);
      }
    });
  };

  function generateQR(containerId, text) {
    var container = document.getElementById(containerId);
    if (!container) return;
    if (typeof qrcode === 'undefined') { // /shared/qrcode.js did not load
      container.textContent = i18n.t('wallet.qr_unavailable');
      return;
    }
    var qr = qrcode(0, 'M');
    qr.addData(text);
    qr.make();
    var img = document.createElement('img');
    img.src = qr.createDataURL(4, 8);
    img.alt = i18n.t('wallet.qr_placeholder');
    container.replaceChildren(img);
  }

  // ── Price Fetching ──

  async function getSOLPrice() {
    var now = Date.now();
    if (cachedPrice && now - priceCacheTime < PRICE_CACHE_MS) {
      return cachedPrice;
    }
    cachedPrice = await HosWallet.getSOLPrice();
    priceCacheTime = now;
    return cachedPrice;
  }

  // ── Balances ──

  async function loadBalances() {
    var now = Date.now();
    if (cachedBalances && now - balanceCacheTime < BALANCE_CACHE_MS) {
      renderBalances(cachedBalances);
      return;
    }

    try {
      var [solBal, usdcBal, solPrice] = await Promise.all([
        HosWallet.getSOLBalance(solAddress),
        HosWallet.getUSDCBalance(solAddress).catch(function () { return null; }), // shown as not known, never as none
        getSOLPrice()
      ]);

      cachedBalances = { sol: solBal, usdc: usdcBal, solPrice: solPrice };
      balanceCacheTime = now;
      renderBalances(cachedBalances);
    } catch (e) {
      console.error('Failed to load balances:', e);
      document.getElementById('balance-sol').textContent = i18n.t('wallet.balance_error');
    }
  }

  function renderBalances(b) {
    var solDisplay = formatAmount(b.sol, 4);
    var solUsd = b.sol * b.solPrice;
    // With no price, or a balance that did not come, what it is all worth is not known.
    var known = b.solPrice > 0 && b.usdc !== null;

    document.getElementById('balance-sol').textContent = solDisplay + ' SOL'; // i18n-exempt: a number and the SOL unit symbol
    document.getElementById('balance-sol-usd').textContent = b.solPrice > 0 ? '$' + formatUSD(solUsd) : '';
    document.getElementById('balance-usdc').textContent = b.usdc === null ? '-' : formatAmount(b.usdc.all, 2);
    document.getElementById('portfolio-total').textContent = known ? '$' + formatUSD(solUsd + b.usdc.all) : '-';
  }

  // ── Transaction History ──

  // Solana can be slow: what did not come is said, with a button that asks again (BUG-672).
  window.loadTransactions = async function () {
    var loadingEl = document.getElementById('tx-loading');
    var againEl = document.getElementById('tx-again');
    loadingEl.style.display = '';
    againEl.style.display = 'none';
    var missing = '';
    try {
      var txs = await HosWallet.getTransactionHistory(solAddress);
      renderTransactionList(txs);
      if (txs.some(function (tx) { return !tx.read; })) missing = 'wallet.tx_some_unread';
    } catch (e) {
      console.error('Failed to load transactions:', e);
      missing = 'wallet.tx_load_failed';
    }
    loadingEl.style.display = 'none';
    if (!missing) return;
    document.getElementById('tx-again-why').textContent = i18n.t(missing);
    againEl.style.display = '';
  };

  function renderTransactionList(txs) {
    var listEl = document.getElementById('tx-list');
    var emptyEl = document.getElementById('tx-empty');

    if (!txs || txs.length === 0) {
      listEl.innerHTML = '';
      emptyEl.style.display = '';
      return;
    }
    emptyEl.style.display = 'none';

    listEl.innerHTML = txs.map(function (tx) {
      // What it moved for this wallet. Some move nothing here, and of some only the time came.
      var dirClass = tx.failed || !tx.amount ? '' : tx.amount < 0 ? 'sent' : 'received'; // i18n-exempt: CSS class names
      var dirLabel = i18n.t(tx.failed ? 'wallet.tx_row_failed' : !tx.read ? 'wallet.tx_unread' : !tx.amount ? 'wallet.tx_other' : tx.amount < 0 ? 'wallet.sent' : 'wallet.received');
      var addr = tx.other || '-';
      var shortAddr = addr.length > 12 ? addr.slice(0, 6) + '...' + addr.slice(-4) : addr;
      var amount = tx.amount ? formatAmount(Math.abs(tx.amount), 6) + ' ' + escapeHtml(tx.token) : '';
      var time = tx.timestamp ? formatTime(tx.timestamp) : '';
      var link = '<a class="tx-link" data-i18n-tip="wallet.view_tx_hint" href="' + scanLink('tx', tx.signature) + '" target="_blank" rel="noopener">' + escapeHtml(i18n.t('wallet.view_tx')) + '</a>';

      return '<li class="tx-item">' +
        '<span class="tx-dir ' + dirClass + '">' + dirLabel + '</span>' +
        '<span class="tx-addr" title="' + escapeHtml(addr) + '">' + escapeHtml(shortAddr) + '</span>' +
        '<span class="tx-amount">' + amount + '</span>' +
        '<span class="tx-time">' + time + '</span>' +
        link +
        '</li>';
    }).join('');
    i18n.apply(listEl);
  }

  /** The page of a transaction ('tx') or a token on Solscan, on the network it is on. */
  function scanLink(kind, id) {
    var net = HosWallet.network();
    return 'https://solscan.io/' + kind + '/' + encodeURIComponent(id) + (net === 'mainnet' ? '' : '?cluster=' + net);
  }

  // ── Send ──

  window.pasteAddress = async function () {
    try {
      var text = await navigator.clipboard.readText();
      document.getElementById('send-to').value = text.trim();
    } catch (e) {
      console.warn('Clipboard read failed:', e);
    }
  };

  window.fillMaxBalance = function () {
    if (!cachedBalances) return;
    var token = document.getElementById('send-token').value;
    if (token === 'SOL') {
      // Reserve ~0.005 SOL for fees
      var max = Math.max(0, cachedBalances.sol - 0.005);
      document.getElementById('send-amount').value = plainAmount(max, 9);
    } else if (token === 'USDC') {
      document.getElementById('send-amount').value = plainAmount(cachedBalances.usdc ? cachedBalances.usdc.send : 0, 6);
    }
    updateSendEstimate();
  };

  window.updateSendEstimate = function () {
    var amount = parseFloat(document.getElementById('send-amount').value) || 0;
    var token = document.getElementById('send-token').value;
    var el = document.getElementById('send-estimate');

    if (!amount || !cachedPrice) {
      el.textContent = '';
      return;
    }

    if (token === 'SOL') {
      el.textContent = '~$' + formatUSD(amount * cachedPrice);
    } else if (token === 'USDC') {
      el.textContent = '~$' + formatUSD(amount);
    }
  };

  /**
   * Payments are made one at a time: while `work` runs, from the look at who is paid until its end is
   * known, any other press does nothing. Two side by side could pay twice.
   */
  async function oneAtATime(work) {
    if (busy) return;
    var buttons = [document.getElementById('btn-review-send'), document.getElementById('btn-send-nft')];
    busy = true;
    buttons.forEach(function (b) { b.disabled = true; });
    try {
      return await work();
    } finally {
      busy = false;
      buttons.forEach(function (b) { b.disabled = false; });
    }
  }

  /** Look at who is to be paid (HosWallet.payee; `mint` for a token), or say what is wrong and return null. */
  async function lookAtPayee(to, mint) {
    if (!/^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(to)) return showError(i18n.t('wallet.bad_address'));
    if (!HosWallet.isWallet(to)) return showError(i18n.t('wallet.not_a_wallet'));
    try {
      var who = await HosWallet.payee(to, mint);
      return who.person ? who : showError(i18n.t('wallet.not_a_wallet'));
    } catch (e) {
      return showError(i18n.t('wallet.payee_unchecked', { error: e.message || e }));
    }
  }

  window.prepareSend = function () { return oneAtATime(reviewSend); };

  async function reviewSend() {
    if (HosWallet.unfinished()) return payAndSay();
    var to = document.getElementById('send-to').value.trim();
    var typed = document.getElementById('send-amount').value;
    var coin = document.getElementById('send-token').value;
    var parts = HosWallet.partsOf(typed, coin);

    if (!to) return showError(i18n.t('wallet.need_recipient'));
    if (!(parseFloat(typed) > 0)) return showError(i18n.t('wallet.need_amount'));
    if (!parts) return showError(i18n.t('wallet.amount_too_fine', { coin: coin, n: coin === 'SOL' ? 9 : 6 }));
    // From here on the amount is what those parts are, never what the box said.
    var shown = HosWallet.amountOf(parts, coin);
    var amount = Number(shown);

    // Check sufficient balance
    if (cachedBalances) {
      if (coin === 'SOL' && amount > cachedBalances.sol - 0.000005) return showError(i18n.t('wallet.low_sol'));
      var usdc = coin === 'USDC' && cachedBalances.usdc;
      if (usdc && amount > usdc.all) return showError(i18n.t('wallet.low_usdc'));
      if (usdc && amount > usdc.send) return showError(i18n.t('wallet.usdc_elsewhere', { n: HosWallet.amountOf(HosWallet.partsOf(usdc.send.toFixed(6), 'USDC'), 'USDC') }));
    }
    var who = await lookAtPayee(to, coin === 'USDC' ? HosWallet.usdc() : null);
    if (!who) return;

    reviewed = { from: solAddress, to: to, coin: coin, parts: parts, opens: who.opens };
    document.getElementById('confirm-fee').textContent = '~0.000005 SOL'; // i18n-exempt: a number and the SOL unit symbol
    // Someone's first USDC opens their account for it, which the payer pays for.
    document.getElementById('confirm-opens').style.display = who.opens ? '' : 'none';

    // Populate confirmation modal
    // Both whole: an address made to look like another shares its first and last letters.
    document.getElementById('confirm-from').textContent = solAddress;
    document.getElementById('confirm-to').textContent = to;
    document.getElementById('confirm-amount').textContent = shown + ' ' + coin;

    // Practice coins are worth nothing.
    var usdAmt = HosWallet.network() !== 'mainnet' ? 0 : coin === 'SOL' ? amount * (cachedPrice || 0) : amount;
    document.getElementById('confirm-usd').textContent = usdAmt ? '$' + formatUSD(usdAmt) : '-';
    // High-value warning
    document.getElementById('send-high-value-warn').style.display = usdAmt > 100 ? '' : 'none';

    hideStatus();
    document.getElementById('send-confirm-modal').classList.add('open');
  }

  // What the box showed is what is sent. The form behind it may say something else by now.
  window.confirmSend = async function () {
    var it = reviewed;
    closeSendModal();
    if (!it) return;
    var end = await oneAtATime(function () { return payAndSay(it); });
    if (end === 'confirmed') document.getElementById('send-amount').value = '';
  };

  /**
   * Make the payment `it` (HosWallet.send), and say what becomes of it. While an earlier payment's end is not known (this page was closed on it, another tab made it, or Solana could not
   * say), that one is looked for in its place and nothing new is sent.
   * @returns how the new payment ended (wallet.js seeThrough), or undefined when none was sent.
   */
  async function payAndSay(it) {
    var before = HosWallet.unfinished(), paid;
    showPending(i18n.t(before ? 'wallet.tx_looking' : 'wallet.broadcasting'));
    if (before) {
      paid = await HosWallet.seeThrough(before);
    } else {
      // send() throws only when nothing was sent, so that is said here and nowhere below.
      try {
        var wallet = await getWalletKey();
        if (!wallet) return void showError(i18n.t('wallet.no_signing_key_connect'));
        paid = await HosWallet.send(it, wallet, function () { showPending(i18n.t('wallet.tx_sent')); });
      } catch (e) {
        console.error('Send failed:', e);
        var why = { not_kept: 'wallet.no_room', other_wallet: 'wallet.other_wallet' }[e.code];
        return void showError(why ? i18n.t(why) : i18n.t('wallet.tx_not_sent', { error: e.message || e }));
      }
    }

    var link = ' <a class="tx-link" data-i18n-tip="wallet.solscan_hint" href="' + scanLink('tx', paid.signature) + '" target="_blank" rel="noopener">' + escapeHtml(i18n.t('wallet.view_on_solscan')) + '</a>';
    var ends = {
      confirmed: ['confirmed', 'wallet.tx_confirmed'],
      failed: ['error', 'wallet.tx_turned_down'],
      expired: ['error', 'wallet.tx_expired'],
      long_ago: ['error', 'wallet.tx_long_ago'],
      unknown: ['pending', 'wallet.tx_unknown']
    };
    var which = before ? i18n.t('wallet.tx_before') + ' ' : '';
    showStatus(ends[paid.end][0], escapeHtml(which + i18n.t(ends[paid.end][1])) + link);
    cachedBalances = null;
    balanceCacheTime = 0;
    loadBalances();
    loadTransactions();
    return before ? undefined : paid.end;
  }

  window.closeSendModal = function () {
    reviewed = null;
    document.getElementById('send-confirm-modal').classList.remove('open');
  };

  // ── Receive ──

  window.showReceiveModal = function () {
    document.getElementById('receive-modal').classList.add('open');
    generateQR('receive-qr', solAddress);
  };

  window.closeReceiveModal = function () {
    document.getElementById('receive-modal').classList.remove('open');
  };

  // ── Stake ──

  async function loadValidators() {
    if (validators.length > 0) return; // Already loaded

    var listEl = document.getElementById('validator-list');
    listEl.innerHTML = '<div style="text-align:center;padding:var(--space-lg);color:var(--text-muted)"><span class="spinner"></span> ' + escapeHtml(i18n.t('wallet.loading_validators')) + '</div>';

    try {
      if (HosWallet.getValidators) {
        validators = await HosWallet.getValidators();
      } else {
        validators = [];
      }
      renderValidators();
      populateValidatorSelect();
    } catch (e) {
      console.error('Failed to load validators:', e);
      listEl.innerHTML = '<div style="color:var(--danger);text-align:center;padding:var(--space-lg)">' + escapeHtml(i18n.t('wallet.validators_failed')) + '</div>';
    }
  }

  function renderValidators() {
    var listEl = document.getElementById('validator-list');
    if (!validators.length) {
      listEl.innerHTML = '<div style="text-align:center;padding:var(--space-lg);color:var(--text-muted);font-style:italic">' + escapeHtml(i18n.t('wallet.no_validators')) + '</div>';
      return;
    }

    listEl.innerHTML = validators.map(function (v) {
      var name = v.name || v.identity || (v.votePubkey ? v.votePubkey.slice(0, 8) + '...' : '-');
      var commission = v.commission != null ? escapeHtml(String(v.commission)) + '%' : '-';
      var stake = v.activatedStake != null ? formatAmount(v.activatedStake / 1e9, 0) + ' SOL' : '-'; // i18n-exempt: a number and the SOL unit symbol
      return '<div role="button" tabindex="0" class="validator-item" data-i18n-tip="wallet.validator_row_hint" ' + hosOn.attr('click', 'selectValidator(' + hosArg(v.votePubkey || '') + ')') + '>' +
        '<span class="v-name">' + escapeHtml(name) + '</span>' +
        '<span class="v-commission">' + commission + '</span>' +
        '<span class="v-stake">' + stake + '</span>' +
        '</div>';
    }).join('');
    i18n.apply(listEl);
  }

  function populateValidatorSelect() {
    var select = document.getElementById('stake-validator');
    if (!validators.length) {
      select.innerHTML = '<option value="">' + escapeHtml(i18n.t('wallet.no_validators_found')) + '</option>';
      return;
    }
    select.innerHTML = validators.map(function (v) {
      var name = v.name || v.identity || (v.votePubkey ? v.votePubkey.slice(0, 12) + '...' : '-');
      var commission = v.commission != null ? ' (' + escapeHtml(String(v.commission)) + '%)' : '';
      return '<option value="' + escapeHtml(v.votePubkey || '') + '">' + escapeHtml(name) + commission + '</option>';
    }).join('');
  }

  window.selectValidator = function (votePubkey) {
    document.getElementById('stake-validator').value = votePubkey;
    // Scroll to stake form
    document.querySelector('#tab-stake .panel').scrollIntoView({ behavior: 'smooth' });
  };

  window.sortValidators = function () {
    var sort = document.getElementById('validator-sort').value;
    if (sort === 'commission') {
      validators.sort(function (a, b) { return (a.commission || 0) - (b.commission || 0); });
    } else if (sort === 'stake') {
      validators.sort(function (a, b) { return (b.activatedStake || 0) - (a.activatedStake || 0); });
    }
    renderValidators();
  };

  async function loadStakeAccounts() {
    var listEl = document.getElementById('stake-accounts-list');
    var emptyEl = document.getElementById('stake-accounts-empty');

    try {
      stakeAccounts = await HosWallet.getStakeAccounts(solAddress);

      if (!stakeAccounts.length) {
        listEl.innerHTML = '';
        emptyEl.style.display = '';
        document.getElementById('staked-amount').textContent = '0 SOL';
        return;
      }

      emptyEl.style.display = 'none';

      var totalStaked = 0;

      listEl.innerHTML = stakeAccounts.map(function (sa) {
        var amount = sa.lamports ? sa.lamports / 1e9 : 0;
        totalStaked += amount;

        var status = sa.status || 'active'; // i18n-exempt: the CSS class for a stake with no status
        var statusClass = status.toLowerCase().replace(/[^a-z]/g, '');
        // A status the network gave is shown as it came; the fallback in the person's language.
        var statusText = sa.status ? escapeHtml(sa.status) : escapeHtml(i18n.t('wallet.stake_active'));
        var amountText = formatAmount(amount, 4) + ' SOL'; // i18n-exempt: a number and the SOL unit symbol
        var validator = sa.validatorName || (sa.votePubkey ? sa.votePubkey.slice(0, 8) + '...' : '-');

        return '<div class="stake-account">' +
          '<span class="sa-status ' + statusClass + '">' + statusText + '</span>' +
          '<span style="flex:1">' + escapeHtml(validator) + '</span>' +
          '<span style="font-weight:600">' + amountText + '</span>' +
          '<button class="btn-small" data-i18n-tip="wallet.unstake_hint" ' + hosOn.attr('click', 'unstakeSOL(' + hosArg(sa.pubkey || '') + ')') + ' style="margin-left:auto">' + escapeHtml(i18n.t('wallet.unstake')) + '</button>' +
          '</div>';
      }).join('');
      i18n.apply(listEl);

      document.getElementById('staked-amount').textContent = formatAmount(totalStaked, 4) + ' SOL'; // i18n-exempt: a number and the SOL unit symbol
    } catch (e) {
      console.error('Failed to load stake accounts:', e);
      listEl.innerHTML = '<div style="color:var(--danger)">' + escapeHtml(i18n.t('wallet.stakes_failed')) + '</div>';
    }
  }

  // Neither is built: they say so and ask for nothing first, no amount, no confirm and no key
  // (BUG-619: the page took wallet.js's prepared data for a sent transaction). They stay plain
  // sentences until a transaction is really made, signed and sent.
  window.stakeSOL = function () { hosNotice(i18n.t('wallet.stake_not_built'), 'info'); };
  window.unstakeSOL = function () { hosNotice(i18n.t('wallet.unstake_not_built'), 'info'); };

  // ── NFTs ──

  async function loadNFTs() {
    if (ownedNFTs.length > 0) return; // Already loaded

    var loadingEl = document.getElementById('nft-loading');
    var gridEl = document.getElementById('nft-grid');
    var emptyEl = document.getElementById('nft-empty');

    try {
      ownedNFTs = await HosWallet.getNFTs(solAddress);

      loadingEl.style.display = 'none';

      if (!ownedNFTs.length) {
        gridEl.innerHTML = '';
        emptyEl.style.display = '';
        return;
      }

      emptyEl.style.display = 'none';
      renderNFTGrid(ownedNFTs);
    } catch (e) {
      console.error('Failed to load NFTs:', e);
      loadingEl.innerHTML = '<span style="color:var(--danger)">' + escapeHtml(i18n.t('wallet.nfts_failed')) + '</span>';
    }
  }

  // Names only: an NFT's picture is on another site, which this site's pages do not contact.
  function renderNFTGrid(nfts) {
    var gridEl = document.getElementById('nft-grid');
    gridEl.innerHTML = nfts.map(function (nft, i) {
      return '<div role="button" tabindex="0" class="nft-card" data-i18n-tip="wallet.nft_card_hint" ' + hosOn.attr('click', 'showNFTDetail(' + hosNum(i) + ')') + '>' +
        '<div class="nft-name">' + escapeHtml(nft.name || i18n.t('wallet.untitled_n', { n: i + 1 })) + '</div>' +
        '</div>';
    }).join('');
    i18n.apply(gridEl);
  }

  window.showNFTDetail = function (index) {
    selectedNFT = ownedNFTs[index];
    if (!selectedNFT) return;

    var content = document.getElementById('nft-detail-content');
    content.innerHTML =
      '<h3 style="margin:0 0 var(--space-md)">' + escapeHtml(selectedNFT.name || i18n.t('wallet.untitled')) + '</h3>' +
      '<p style="overflow-wrap:anywhere;font-family:var(--font-mono)">' + escapeHtml(selectedNFT.mint) + '</p>' +
      '<p style="color:var(--text-secondary)">' + escapeHtml(i18n.t('wallet.nft_picture')) + '</p>' +
      '<a class="tx-link" data-i18n-tip="wallet.solscan_hint" href="' + scanLink('token', selectedNFT.mint) + '" target="_blank" rel="noopener">' + escapeHtml(i18n.t('wallet.view_on_solscan')) + '</a>';
    i18n.apply(content);
    document.getElementById('btn-send-nft').style.display = canPay ? '' : 'none';

    document.getElementById('nft-detail-modal').classList.add('open');
  };

  window.closeNFTModal = function () {
    document.getElementById('nft-detail-modal').classList.remove('open');
    selectedNFT = null;
  };

  window.promptSendNFT = async function () {
    var nft = selectedNFT;
    if (!nft || busy) return;
    var to = (prompt(i18n.t('wallet.nft_to_prompt')) || '').trim();
    if (!to) return;
    closeNFTModal(); // what becomes of it is said above the tabs, whichever box or tab is open by then

    var end = await oneAtATime(async function () {
      if (HosWallet.unfinished()) return payAndSay();
      var who = await lookAtPayee(to, nft.mint);
      if (!who) return;
      hideStatus();
      // Its address too: anybody can give an NFT the name of another.
      var ask = i18n.t('wallet.send_nft_confirm', { name: nft.name || i18n.t('wallet.this_nft'), mint: nft.mint, from: solAddress, to: to });
      if (who.opens) ask += ' ' + i18n.t('wallet.opens_nft_account');
      ask += ' ' + i18n.t('wallet.network') + ': ' + document.getElementById('confirm-network').textContent + '.';
      if (!await holdConfirm(ask, { seconds: 5 })) return;
      return payAndSay({ from: solAddress, to: to, nft: nft.mint, opens: who.opens });
    });
    if (end !== 'confirmed') return;
    ownedNFTs = [];
    loadNFTs();
  };

  // ── The Wallet Key ──

  // The wallet's own key ({ privateKey, publicKey, publicKeyHex, address }), which is what
  // wallet.js send() takes. Since 2026-11-19 it is DERIVED
  // from the identity seed under its own label (HosWallet.walletKeyFromSeed); before, this
  // returned the identity's own key, whose private half IS the seed, so signing a transfer used
  // the root of the whole account. Made fresh on each call, from the seed, never kept.
  async function getWalletKey() {
    var seed = await identitySeed();
    return seed ? HosWallet.walletKeyFromSeed(seed) : null;
  }

  // The identity's 32-byte seed (/shared/pq-relay-auth.js getPqRecoverySeed, as the Recovery page
  // reads it). Null when nobody is signed in in this browser, or with its key left locked.
  async function identitySeed() { return window.getPqRecoverySeed(); }

  // ── Formatting ──

  function formatAmount(val, decimals) {
    if (val == null || isNaN(val)) return '0';
    return Number(val).toLocaleString('en-US', {
      minimumFractionDigits: 0,
      maximumFractionDigits: decimals
    });
  }

  /** A number as a number box takes it: no commas, and never rounded up past what there is. */
  function plainAmount(val, decimals) {
    var unit = Math.pow(10, decimals);
    return (Math.floor(val * unit + 1e-6) / unit).toFixed(decimals).replace(/\.?0+$/, '');
  }

  function formatUSD(val) {
    if (val == null || isNaN(val)) return '0.00';
    return Number(val).toLocaleString('en-US', {
      minimumFractionDigits: 2,
      maximumFractionDigits: 2
    });
  }

  function formatTime(ts) {
    try {
      var d = new Date(typeof ts === 'number' ? ts * 1000 : ts);
      var now = new Date();
      var diff = now - d;
      if (diff < 60000) return i18n.t('wallet.time_just_now');
      if (diff < 3600000) return i18n.t('wallet.minutes_ago', { n: Math.floor(diff / 60000) });
      if (diff < 86400000) return i18n.t('wallet.hours_ago', { n: Math.floor(diff / 3600000) });
      if (diff < 604800000) return i18n.t('wallet.days_ago', { n: Math.floor(diff / 86400000) });
      return d.toLocaleDateString();
    } catch (e) {
      return '';
    }
  }

  function escapeHtml(str) {
    if (!str) return '';
    return String(str).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
  }

  // ── Status Display ──

  // One place for all of them, above the tabs.
  function showStatus(look, html) {
    var el = document.getElementById('pay-status');
    el.className = 'tx-status ' + look;
    el.innerHTML = html;
    i18n.apply(el);
    el.style.display = '';
    el.scrollIntoView({ block: 'nearest' });
  }

  function showPending(msg) { showStatus('pending', '<span class="spinner"></span> ' + escapeHtml(msg)); } // i18n-exempt: the name of a look, not a word
  /** @returns null, for a caller that stops there. */
  function showError(msg) { showStatus('error', escapeHtml(msg)); return null; } // i18n-exempt: the name of a look, not a word
  function hideStatus() { document.getElementById('pay-status').style.display = 'none'; }

})();
