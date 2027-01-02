# A price over time: candles or a line, and where old prices come from

Code: `crates/humanity-protocol/src/candles.rs` (the sums), `src/gui/widgets/candle_chart.rs` (the app's chart); `web/shared/candles.js`,
`web/shared/candle-chart.js`, `web/shared/candle-chart.css` (the website's). Both are held to `scripts/tests/fixtures/candles-v1.json`.
Status: **rungs 1 to 4 built, 2027-01-01**: the chart stands on the Theme page with a made-up price, and in the report of "Check a coin" with real ones
(`src/gui/pages/coin_prices.rs`, `web/shared/coin-prices.js`). Where those come from is the dated finding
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
3. **The whole past of a coin with few trades could be read once, trade by trade,** and would then have candles from its first day. Not built: HOS alone
   had 82,410 trades in its first six days, and reading those takes about as many days at half of a free plan's questions.

It takes a Solana server of the owner's own (`SOLANA_RPC_URL`); a free plan is enough. Without one a server shows the price of now and no chart, and says so.

## Rungs

1. **The chart itself**, in both apps, with a made-up price on the Theme page. Built.
2. **The server reads trades** of the coins people look at, keeps candles of 5 minutes in dollars, as SOL was worth then, and answers with a
   `Series`. A coin is followed for 30 days after somebody last looked at it. Nobody is written down. Built: see below.
3. **"Check a coin" shows it**, in both apps, HOS's notice beside it. Built: see below.
4. **The time before**: single prices, asked for a few at a time. Built: see below.
5. **Prices of food and materials** in the same chart, from the public figures of `docs/design/colonies.md` where they fit.

## The chart in "Check a coin"

`src/gui/pages/coin_prices.rs`, `web/shared/coin-prices.js`. Checked against the code on 2027-01-01.

- **Where:** under the coin's name and over the first answer. What stands above the name is the notice of who here earns from that coin, so the two are
  always seen together.
- **When it asks:** once a minute while the report is on screen, like the report itself, and at once when another stretch of time or another step is chosen.
  While the server reads a coin's first trades, every 15 seconds. The question holds the coin, the stretch and the step, and nothing about the person.
- **No chart is said, not hidden:** one line for each reason a server gives, in place of the chart. Only of a coin with no known price is the part left
  out, because the report already says "Not known" there, and on a server whose owner turned "Check a coin" off or that is older than the chart.
- **Prices that do not come** leave the older ones where they are. The line under the chart says from when every trade was read, and how far back single
  prices were looked up before that.

## How the server reads trades

`crates/humanity-protocol/src/coin_trades.rs` (what a transaction says), `src/relay/coin_trades.rs` (the questions), `src/relay/storage/coin_prices.rs` (what
is kept), `POST /api/v2/coin/prices` with `{"address", "range", "step"}`. Checked against the code on 2027-01-01.

- **Once a minute** for a coin somebody looked at in the last ten minutes, every 15 minutes for any other it follows. Nothing is lost in between: the
  list of transactions waits on the blockchain.
- **What a trade is:** the place where the coin trades holds its coins and its SOL in two accounts, and a transaction says what both held before and after.
  One up and the other down is a trade. Both up or both down is somebody who put money in or took it out.
- **Its price** is the one change divided by the other. Who buys and sells in one transaction leaves crumbs whose ratio means nothing; then the price the
  place itself had afterwards is taken.
- **Dollars:** the last trade before it in a large pool of SOL against USDC, looked up once for each five minutes.
- **Too many trades** to read in one go (400): one price is kept, and the stretch stays not known. So does the moment of a transaction that is still not
  there ten minutes after it was listed.
- **How much is asked** stands in `data/coins/known_programs.json`, `trades`: 5 questions a second, 30,000 a day, 12 coins at once.
- **Why there may be no chart**, in the answer: `no_server` (the owner named no Solana server), `no_price` (nowhere known to read one), `full` (12 coins
  are followed already), `reading` (the first trades are being read).

## The time before

`src/relay/coin_past.rs`; the blocks found are kept in the table `past_blocks`. Checked against the code on 2027-01-01.

- **Which moments:** the full hours of the last 168, then the full days of the last 365 (`trades.past` in the data file), from the newest back. Ten in
  a round, for all coins together, so a coin's week is there after about seven minutes and its year after about twenty.
- **How one is found:** a few guesses at a block's number lead to one written down in the five minutes before the moment (`getBlockTime`), and its first
  transaction (`getBlock`) leads to the coin's last trade before it. The guesses go by how fast blocks were written near there, measured as it goes.
- **What it costs:** about seven questions for the first coin. The block and what SOL was worth are kept, so the next coin needs two.
- **What is told:** the price that stood at that block, in the dollars of that time. A dot for each where there is room, and a thin line between them;
  never a candle. A look further back than a week gets no more prices than the chart has room for.
- **Where it ends:** at the first trade in the place where the coin trades today. What a coin cost in a first sale that is over is not looked up.
- **The trades come first:** the past takes no more than half of a day's questions, and rests for ten minutes when Solana's server does not answer. Some
  keep no old blocks; then the chart begins where the trades do.

## Cost

Drawing: a few hundred shapes; the app's budget for it is 1 ms a frame (not measured yet). The server: one short question a minute for each coin followed, and one for each trade. What a
reader fetches: at most 1,000 candles, about 115 KB, 34 KB packed (measured on the made-up price).
