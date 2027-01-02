// Check a coin, a bar on the Donate page under the Money part (2026-12-22 on the Wallet page, here since
// 2027-01-01, when that page left: docs/design/wallet.md). Paste any coin's address, and see what the Solana
// blockchain says about who can change it (docs/design/coin-check.md). It needs no key and no name, and
// while the bar is closed nobody is asked anything.
//
// The markup is the page's (web/pages/donate.html); asking and drawing are coin-facts.js, and the chart of what it
// traded for is coin-prices.js. The desktop's twin
// is src/gui/pages/coin_check.rs.
(function () {
  'use strict';

  let isOpen = false;
  let coinInstead = ''; // the coin that the checked address holds some of
  let coinExample = null; // what the checker opens on, { coin, line } (CoinFacts.example)
  let coinAsked = '';   // the coin being read now
  let coinTold = null;  // what came of the last one, { report } or { why }
  let coinReadAt = 0;   // when the coin shown was last asked about, by this computer's clock
  let coinTimer = 0;    // the wait until it is asked about again

  document.addEventListener('DOMContentLoaded', function () {
    var bar = document.getElementById('coin-bar');
    bar.addEventListener('click', function () {
      isOpen = !isOpen;
      bar.setAttribute('aria-expanded', String(isOpen));
      document.getElementById('coin-check').hidden = !isOpen;
      if (isOpen) openChecker(); else clearTimeout(coinTimer);
    });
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
  });

  /**
   * The checker opens on an example, a coin named in the server's data. The operator, 2026-12-23: "I figure
   * we default to me and explaining what people are looking at. Then they can click to search a new CA and
   * the data for the CA comes up." Its facts are asked for when the bar is opened, never before, and
   * whatever the person put in the box stays, however often the bar is closed.
   */
  async function openChecker() {
    if (!coinExample) {
      coinExample = await CoinFacts.example();
      if (!coinExample) return; // asked for again the next time the bar is opened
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
    CoinPrices.show(CoinFacts.draw(document.getElementById('coin-report'), report), report.address);
    document.getElementById('coin-fresh').textContent = i18n.t('coin_check.kept_fresh');
    coinReadAt = Date.now();
    keepFresh();
  }

  /**
   * Read the coin shown again a minute after it was last read, while somebody can see it: not in a closed
   * bar, and not while the page is hidden. Its server keeps what it read for a minute too, so however
   * many people look, Solana is asked once. What does not come is said, and the older answers stay with the
   * time they carry.
   */
  function keepFresh() {
    clearTimeout(coinTimer);
    if (!coinTold || !coinTold.report || document.hidden || !isOpen) return;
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
})();
