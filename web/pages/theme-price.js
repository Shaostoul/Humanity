// The made-up price on the Theme page's Maps and charts (docs/design/price-chart.md): a month of hours and a day of 5
// minutes, the same every time but for their end, which is now. The app's twin is `price` in src/gui/pages/theme_page/charts.rs.
import { candleChart } from '/shared/candle-chart.js';
import { from, gathered, madeUp } from '/shared/candles.js';

const HOUR = 3600;
const now = Math.floor(Date.now() / 1000);

document.getElementById('price-sample').append(candleChart({
  label: window.i18n.t('theme_page.charts.price_of'),
  money: (number) => `$${number}`,
  coins: 1000000,
  ask: async (range, step) => {
    const all = step < HOUR ? madeUp(step, (24 * HOUR) / step, now) : madeUp(HOUR, 24 * 30, now);
    return { series: gathered(range ? from(all, now - range) : all, step), age: 36 * 24 * HOUR };
  },
}).box);
