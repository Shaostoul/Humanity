# A price over time: candles or a line, and where old prices come from

Code: `crates/humanity-protocol/src/candles.rs` (the sums), `src/gui/widgets/candle_chart.rs` (the app's chart); `web/shared/candles.js`,
`web/shared/candle-chart.js`, `web/shared/candle-chart.css` (the website's). Both are held to `scripts/tests/fixtures/candles-v1.json`.
Status: **rung 1 built, 2027-01-01**: the chart stands on the Theme page with a made-up price. Where real prices come from is the dated finding
`docs/reference/findings/2027-01-01-past-prices-of-a-coin.md`.

The operator, 2027-01-01: "Can we show a chart? Can we add the chart? People really seem to like the candles and stuff."

## What it shows

One piece, for every page that has a price: "Check a coin" first, food and materials later.

- **Candles or a plain line**, by choice. **The price of one or the value of them all**, where the page says how many there are.
- **Steps** of 5 minutes, 1 hour, 4 hours and 1 day, **stretches** of a day to everything. Only the steps that fit a stretch are offered, and the
  one that fits best is taken until somebody chooses.
- **What was traded**, as bars under the prices.
- **One candle in words** above the prices: when, first, highest, lowest, last, traded. The newest one, or the one a mouse is over, a finger tapped
  or the arrow keys went to.
- **Closer, Further, Whole** as buttons, the plus and minus keys, the control key with the wheel, and two fingers. Dragging goes through the time. A
  finger that goes up or down scrolls the page. Somebody who stands at the newest price goes on with it when more comes.
- **The last price** as a dotted line with its amount.

## Rules

- **Facts only, the same for every coin.** No button to buy or sell, no link to a place that trades, no arrow or word that calls a price good.
  Beside HOS stands who earns from it, as everywhere.
- **One color.** A candle that ended higher is hollow, one that ended lower is filled, and the words under the chart say so. Red and green would
  say that one way is good, and many people cannot tell them apart.
- **"Not known" is never drawn over.** A stretch nobody read is hatched and says so, and no line crosses it. A stretch in which nobody traded is
  something else: there the price is known to have stayed, and the words say that.
- **A single price looked up for a past moment is a dot, never a candle**: what lay between is not known.
- **No candle narrower than 6 points.** Where more are asked for than fit, neighbors are drawn as one, and the chart says how long each stands for.

## The data

What a page gives the chart (`Series`):

| Field | What it is |
| --- | --- |
| `step` | How many seconds a candle stands for. |
| `candles` | `at` (when it begins), `open`, `high`, `low`, `close`, and `traded` (left empty where the amount is not known). Oldest first, none for a stretch without a trade. |
| `known` | The stretches of which every trade was read, as pairs of moments. |
| `prices` | Single prices looked up for the time before, as pairs of a moment and a price. |
| `apart` | How far apart two of those may lie and still be joined by a line. |

Anything that does not fit this (out of order, a highest under a lowest, a candle outside what is known) is refused, and the page says that it got no answer.

## Where real prices come from

From Solana itself, asked by our server for everybody, so that nobody's address goes to a stranger. No price service: GeckoTerminal has the candles, under
terms this program cannot meet.

1. **From the day somebody first looks at a coin: every trade.** Once a minute the server asks for the pool's new transactions and reads each.
2. **The time before: one price for each hour or day**, about five questions each.
3. **HOS's whole past can be read once, trade by trade.**

It takes a Solana server of the owner's own (`SOLANA_RPC_URL`); a free plan is enough. Without one a server shows the price of now and no chart, and says so.

## Rungs

1. **The chart itself**, in both apps, with a made-up price on the Theme page. Built.
2. **The server reads trades** of the coins people look at, keeps candles of 5 minutes in SOL with SOL's price in dollars beside them, and answers with a
   `Series`. A coin is followed for 30 days after somebody last looked at it. Nobody is written down.
3. **"Check a coin" shows it**, in both apps, HOS's notice beside it.
4. **The time before**: single prices, asked for a few at a time.
5. **Prices of food and materials** in the same chart, from the public figures of `docs/design/colonies.md` where they fit.

## Cost

Drawing: a few hundred shapes; the app's budget for it is 1 ms a frame (not measured yet). The server: one short question a minute for each coin followed, and one for each trade. What a
reader fetches: at most 1,000 candles, about 115 KB, 34 KB packed (measured on the made-up price).
