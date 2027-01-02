// What the blockchain says about a coin, drawn (2026-12-22, docs/design/coin-check.md).
//
// The server reads the coin and answers with a report (crates/humanity-protocol/src/coin_facts.rs):
// questions, their answers and what each means, every sentence by its key. This asks for one and draws
// it, wherever a coin's facts belong: Check a coin first (web/shared/coin-check.js), which
// opens on the coin `example` names. The desktop's twin is src/gui/widgets/coin_facts.rs, with src/gui/pages/coin_check.rs.
//
// The look says nothing the words do not: no colour for good or bad, or for up or down, and no score. An answer that
// was not read, or only in part, says so beside its question, and a sentence this page does not have is
// said to be missing rather than left out. Everything goes in as text, never as markup: a coin's name is
// whatever its maker typed.
(function () {
  'use strict';

  /** Long enough for a server where others are being answered first, which gives up after 24 seconds. */
  var WAIT_MS = 30000;
  var ADDRESS = /^[1-9A-HJ-NP-Za-km-z]{32,44}$/;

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
    if (!ADDRESS.test(address)) return { why: 'coin_check.not_address' };
    var answer;
    try {
      answer = await fetch('/api/v2/coin/check', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ address: address }),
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

  /**
   * The coin a checker opens on, to show how a check works, and the key of the line over its box that says
   * who here earns from which coin: `{ coin, line }`, with `coin` empty for none. Both are rows of this
   * server's data/coins/known_programs.json, so its owner can name another coin, or none. Only the line of
   * the example's own coin may tell of an example. null when the file could not be read.
   */
  async function example() {
    try {
      var answer = await fetch('/data/coins/known_programs.json', { cache: 'no-cache' });
      if (!answer.ok) return null;
      var known = await answer.json();
      var coin = String(known.example || '').trim();
      if (!ADDRESS.test(coin)) coin = '';
      var earned = (known.disclosures || []).find(function (one) { return one.coin === coin; });
      var line = earned && String(earned.as_example);
      return { coin: coin, line: /^coin_check\./.test(line) && i18n.has(line) ? line : 'coin_check.maker' };
    } catch (e) {
      return null;
    }
  }

  /** The words of one sentence, `time` being when Solana was asked. Only the checker's own can be named,
   *  whatever the server sends. */
  function words(say, time) {
    if (!say || !/^coin_facts\./.test(say.say) || !i18n.has(say.say)) return i18n.t('coin_check.newer');
    return i18n.t(say.say, Object.assign({ time: time }, say.with));
  }

  function add(to, tag, text, cls) {
    var el = document.createElement(tag);
    if (text) el.textContent = text;
    if (cls) el.className = cls;
    to.appendChild(el);
    return el;
  }

  /** An address on the blockchain, with a button that copies it. */
  function address(to, written) {
    var line = add(to, 'div', '', 'coin-facts-address');
    var shown = add(line, 'span', written);
    shown.setAttribute('translate', 'no');
    var copy = add(line, 'button', i18n.t('common.copy'), 'hos-button secondary');
    copy.type = 'button';
    copy.setAttribute('data-tip-desc', i18n.t('coin_check.copy_hint'));
    copy.addEventListener('click', async function () {
      // Whatever stands there now: a later reading may have come from another pool.
      try { await navigator.clipboard.writeText(copy.previousElementSibling.textContent); } catch (e) { return; }
      copy.textContent = i18n.t('common.copied');
      setTimeout(function () { copy.textContent = i18n.t('common.copy'); }, 1500);
    });
  }

  /** The place for what the coin traded for: coin-prices.js draws it. */
  var PAST = 'coin-facts-past';

  /** Put what changed from `was` to `now` in its place, and leave the rest: what somebody has selected, and the
   *  button they are on, stay theirs when the same coin is read again. */
  function renew(was, now) {
    if (was.className === PAST && now.className === PAST) return; // the chart sees to itself
    var before = Array.from(was.children), after = Array.from(now.children);
    var same = was.tagName === now.tagName && was.className === now.className && before.length === after.length;
    if (!same || (!after.length && was.textContent !== now.textContent)) was.replaceWith(now);
    else after.forEach(function (one, i) { renew(before[i], one); });
  }

  /** Draw `report` into `box`: any notice first, then its answers, then when it was read and its limits. The
   *  same coin again changes only what is different. Gives back the place under the coin's name. */
  function draw(box, report) {
    var all = document.createElement('div');
    all.className = 'coin-facts';
    var time = new Date(report.read_at).toLocaleString();
    if (report.notice) add(all, 'p', words(report.notice, time), 'coin-facts-notice');
    // The coin's short name, with a "$" before it as people write one. The server made it fit to stand alone.
    if (report.ticker) add(all, 'p', report.ticker, 'coin-facts-ticker');
    add(all, 'h3', i18n.t('coin_check.checked', { address: report.address }));
    add(all, 'div', '', PAST);
    report.answers.forEach(function (answer) {
      var part = add(all, 'section');
      var ask = add(part, 'h4');
      add(ask, 'span', words(answer.ask, time));
      if (answer.known !== 'all') add(ask, 'span', i18n.t(answer.known === 'part' ? 'coin_check.part_known' : 'coin_check.not_known'), 'coin-facts-known');
      var say = function (cls) { return function (one) { add(part, 'p', words(one, time), cls); }; };
      (answer.answer || []).forEach(say());
      if (answer.rows && answer.rows.length) {
        var rows = add(part, 'ul');
        answer.rows.forEach(function (row) { add(rows, 'li', words(row, time)); });
      }
      if (answer.look_up) address(part, answer.look_up);
      (answer.after || []).forEach(say());
      (answer.means || []).forEach(say('means'));
    });
    var limits = add(all, 'div', '', 'coin-facts-limits');
    add(limits, 'p', i18n.t('coin_check.read_at', { time: time }));
    add(limits, 'p', i18n.t('coin_check.limits'));
    if (box.children.length) renew(box.children[0], all);
    else box.replaceChildren(all);
    return Array.from(box.children[0].children).find(function (one) { return one.className === PAST; });
  }

  window.CoinFacts = { ask: ask, draw: draw, example: example };
})();
