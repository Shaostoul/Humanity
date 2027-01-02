// What a coin traded for, in the report of "Check a coin" (docs/design/price-chart.md, rung 3): a chart under the coin's
// name, beside the notice that says who here earns from it. Where there is no chart, one line says why.
//
// The website asks its own server (POST /api/v2/coin/prices), which reads the trades from Solana; the question holds the coin
// and the stretch of time, and nothing about the person. coin-check.js calls CoinPrices.show(place, coin) each time it has
// read the coin, which is once a minute while somebody looks. The desktop's twin is src/gui/pages/coin_prices.rs.

import { candleChart, momentWords } from '/shared/candle-chart.js';
import { sound } from '/shared/candles.js';

/** How soon to ask again while the server reads a coin's first trades. */
const SOON = 15000;
/** Why there is no chart, in the words' keys. Of a coin whose price is nowhere known the report itself says so. */
const WHY = { no_server: 'coin_check.past.no_server', full: 'coin_check.past.full', reading: 'coin_check.past.reading', no_chart: '', no_answer: 'chart.no_answer' };

const el = (tag, key) => {
  const n = document.createElement(tag);
  if (key) { n.setAttribute('data-i18n', key); n.textContent = window.i18n.t(key); }
  return n;
};

/** { series, since, each, coins }, or { why }. */
async function prices(coin, range, step) {
  try {
    const answer = await fetch('/api/v2/coin/prices', {
      method: 'POST', headers: { 'Content-Type': 'application/json' }, signal: AbortSignal.timeout(30000),
      body: JSON.stringify({ address: coin, range, step }),
    });
    // Turned off, or a server that does not know the question.
    if ([403, 404, 405].includes(answer.status)) return { why: 'no_chart' };
    const got = answer.ok && (await answer.json()).result;
    if (got && got.why) return { why: got.why === 'no_price' ? 'no_chart' : got.why in WHY ? got.why : 'no_answer' };
    return got && sound(got.series) ? got : { why: 'no_answer' };
  } catch (e) {
    return { why: 'no_answer' };
  }
}

/** The part of the report about one coin. */
function part(coin) {
  const box = el('section'), line = el('p'), since = el('p');
  since.className = 'means';
  let shown = false, soon = 0, coins = 0;
  const chart = candleChart({
    label: window.i18n.t('coin_check.past.title'),
    money: (number) => `$${number}`,
    get coins() { return coins; },
    ask: async (range, step) => {
      const got = await prices(coin, range, step);
      clearTimeout(soon);
      if (got.why) {
        if (shown) return null; // the older prices stay
        box.hidden = !WHY[got.why];
        line.textContent = WHY[got.why] && window.i18n.t(WHY[got.why]);
        if (got.why === 'reading') soon = setTimeout(() => { if (!document.hidden && box.offsetParent) chart.again(); }, SOON);
        return null;
      }
      shown = true;
      box.hidden = false;
      coins = got.coins;
      line.hidden = true;
      const each = got.each || got.since; // from when every trade was read; before that there are single prices
      since.textContent = window.i18n.t('coin_check.past.since', { time: momentWords(each) });
      if (got.since < each) since.textContent += ` ${window.i18n.t('coin_check.past.before', { since: momentWords(got.since) })}`;
      chart.box.hidden = false; // before it is drawn, which goes by its width
      return { series: got.series, age: Math.max(0, Math.floor(Date.now() / 1000) - got.since) };
    },
  });
  chart.box.hidden = true;
  line.textContent = window.i18n.t('chart.waiting');
  box.append(el('h4', 'coin_check.past.title'), line, chart.box, since);
  return { coin, box, again: chart.again };
}

let now = null;

window.CoinPrices = {
  /** Show the chart of `coin` in `place`, or read it again when it is the one shown. */
  show(place, coin) {
    if (now && now.coin === coin) now.again();
    else now = part(coin);
    if (now.box.parentNode !== place) place.replaceChildren(now.box);
  },
};
