// What the blockchain says about a coin, drawn (2026-12-22, docs/design/wallet.md, "Checking a coin").
//
// The server reads the coin and answers with a report (crates/humanity-protocol/src/coin_facts.rs):
// questions, their answers and what each means, every sentence by its key. This asks for one and draws
// it, wherever a coin's facts belong: the Wallet's coin checker first (web/pages/wallet-app.js). The
// desktop's twin is src/gui/widgets/coin_facts.rs, with src/gui/pages/coin_check.rs.
//
// The look says nothing the words do not: no colour for good or bad, no score, no price. An answer that
// was not read, or only in part, says so beside its question, and a sentence this page does not have is
// said to be missing rather than left out. Everything goes in as text, never as markup: a coin's name is
// whatever its maker typed.
(function () {
  'use strict';

  /** Long enough for a server where others are being answered first, which gives up after 24 seconds. */
  var WAIT_MS = 30000;

  /** Why there is no report, as a key among the words: from the answer's code and what it wrote. */
  function whyNot(code, error) {
    if (code === 403 && error === 'feature_disabled') return 'coin_check.off';
    if (error === 'bad_question') return 'coin_check.not_address';
    if (error === 'solana_unreachable' || error === 'solana_refused') return 'coin_check.solana_silent';
    if (code === 429) return 'coin_check.too_many';
    // A server that does not know the question refuses it before it gets to words of its own.
    if (!error && [400, 404, 405, 422].indexOf(code) >= 0) return 'coin_check.not_here';
    return 'coin_check.unreachable';
  }

  /** Ask this server about the coin at `address`: `{ report }`, or `{ why }`, the key of the reason. */
  async function ask(address) {
    // Whatever else was pasted, a key or a phrase by mistake, never leaves this page.
    if (!/^[1-9A-HJ-NP-Za-km-z]{32,44}$/.test(address)) return { why: 'coin_check.not_address' };
    var answer;
    try {
      answer = await fetch('/api/v2/solana/read', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ network: 'mainnet', ask: { coin: { address: address } } }),
        signal: AbortSignal.timeout(WAIT_MS),
      });
    } catch (e) {
      return { why: 'coin_check.unreachable' };
    }
    var said = null;
    try { said = await answer.json(); } catch (e) { /* not in the server's own words */ }
    if (!answer.ok) return { why: whyNot(answer.status, said && said.error) };
    var report = said && said.result;
    // Of the coin asked about, or it is no answer.
    if (!report || report.address !== address || !Array.isArray(report.answers)) return { why: 'coin_check.not_here' };
    return { report: report };
  }

  /** The words of one sentence. Only the checker's own can be named, whatever the server sends. */
  function words(say) {
    if (!say || !/^coin_facts\./.test(say.say) || !i18n.has(say.say)) return i18n.t('coin_check.newer');
    return i18n.t(say.say, say.with || {});
  }

  function add(to, tag, text, cls) {
    var el = document.createElement(tag);
    if (text) el.textContent = text;
    if (cls) el.className = cls;
    to.appendChild(el);
    return el;
  }

  /** Draw `report` into `box`: any notice first, then its answers, then when it was read and its limits. */
  function draw(box, report) {
    var all = document.createElement('div');
    all.className = 'coin-facts';
    if (report.notice) add(all, 'p', words(report.notice), 'coin-facts-notice');
    add(all, 'h3', i18n.t('coin_check.checked', { address: report.address }));
    report.answers.forEach(function (answer) {
      var part = add(all, 'section');
      var ask = add(part, 'h4');
      add(ask, 'span', words(answer.ask));
      if (answer.known !== 'all') add(ask, 'span', i18n.t(answer.known === 'part' ? 'coin_check.part_known' : 'coin_check.not_known'), 'coin-facts-known');
      var say = function (cls) { return function (one) { add(part, 'p', words(one), cls); }; };
      (answer.answer || []).forEach(say());
      if (answer.rows && answer.rows.length) {
        var rows = add(part, 'ul');
        answer.rows.forEach(function (row) { add(rows, 'li', words(row)); });
      }
      (answer.after || []).forEach(say());
      (answer.means || []).forEach(say('means'));
    });
    var limits = add(all, 'div', '', 'coin-facts-limits');
    add(limits, 'p', i18n.t('coin_check.read_at', { time: new Date(report.read_at).toLocaleString() }));
    add(limits, 'p', i18n.t('coin_check.limits'));
    box.replaceChildren(all);
  }

  window.CoinFacts = { ask: ask, draw: draw };
})();
