# Where the past prices for a candle chart can come from

**Researched 2027-01-01.** It adds to [the finding of 23 December](2026-12-23-a-price-chart-for-any-coin.md), which
compared five sources and recommended our server's own readings, which start empty. A chart with candles asks for more:
the first, the most, the least and the last price of each stretch of time, and how much money changed hands.

## The question

Where can every coin's past prices come from, with candles and the amount traded, without handing our readers to a
price service?

## The short answer

**From the chain itself, all of it, in two ways. Both need a Solana server of the owner's own; a free plan is enough.**

1. **From the day somebody first looks at a coin: every trade.** Once a minute the server asks for the list of the
   pool's new transactions and reads each one. A trade says what was paid and how much, so the candles are real ones
   and the amount traded is known. After a pause the list is still there, so the stretch it missed is read afterwards.
2. **The time before that: one price for each hour or day.** The finding of 23 December said that the list can only be
   walked from today backwards. That was wrong in practice: the list can be asked from any transaction on, also one
   of somebody else's. So a block of the wanted hour leads straight to the coin's last trade before it, for about five
   questions. Such a stretch is drawn as a line, never as candles: the most and the least in between are not known.
3. **For a coin with as few trades as HOS the whole past can be read once, trade by trade,** and then has candles from
   its first day.

**No price service.** GeckoTerminal has the candles, but under terms this program cannot meet (Finding 4).

**What it takes from the owner of a server:** a free account with a Solana provider, and its address in the server's
settings (`SOLANA_RPC_URL`). The same address turns on the row of the largest accounts in "Check a coin". Without it a
server shows the price of now and no chart, and says so.

## Finding 1: a trade can be read whole

**Source:** measured on `api.mainnet-beta.solana.com`, 2027-01-01, on HOS's main pool
(`G6sTPKnF5ACL8gDg9ctq1GzL4k5ponK93mmdEaFN8mvd`).

- `getTransaction` says what each account of the pool held before and after. The two changes are the trade: 90,648
  coins out and 0.0799 SOL in is 0.000000881 SOL a coin. This works for every pool, whatever program runs it.
- Where both change the same way somebody put money into the pool or took it out: no trade.
- One answer measured 18 KB. HOS's pool had 11,000 transactions in 98 minutes of 1 January (17:35 to 19:13 UTC), of which
  5,127 went through, and 1,000 in the nearly eight hours after that, of which 683 did.

## Finding 2: any hour of the past is about five questions away

**Source:** measured the same day.

| Days back | The block asked for | HOS's last trade before it | One SOL then |
|---|---|---|---|
| 1.6 | 2026-12-31 12:12 UTC, 28 KB | 0.000001241 SOL at 11:45 | $61.29 |
| 3.8 | 2026-12-29 08:15 UTC, 50 KB | 0.0000009635 SOL at 08:13 | $59.52 |
| 7.6 | 2026-12-25 13:26 UTC, 50 KB | 0.0000007005 SOL at 13:26 | $61.44 |

- 16 questions for the three: the block's transactions (`getBlock`), the pool's list from the first of them on
  (`getSignaturesForAddress` with `before`), the trade, and the same two for the pool of SOL against USDC, which gives
  the dollars. The block and the dollars serve every coin and need asking once.
- How far back a block lies cannot be counted from its number: at the 0.4 seconds a block that older texts give, these were
  asked for as 3, 7 and 14 days ago. The server looks a block's time up and goes nearer (`getBlockTime`).
- A year of days is under 2,000 questions, once, for a coin of any size.

## Finding 3: listening does not work on the free public server

**Source:** measured the same day.

- `logsSubscribe` sent 267 transactions of a busy pool and then dropped the line after 28 seconds. A server that only
  listens would lose trades without noticing. Asking for the list once a minute loses nothing.
- After about ten questions for a transaction in a few seconds the public server refused ("Too many requests for a
  specific RPC call"). The finding of 22 December holds: it is not meant for a public site.

## Finding 4: the terms, read anew

- **CoinGecko, for GeckoTerminal too** ([terms](https://www.coingecko.com/en/api_terms), "Latest Version: 5 Sept 2025"; the
  [page of the free access](https://docs.coingecko.com/docs/keyless-public-api.md), no date, says that they cover both).
  Unchanged since 23 December: a credit, a user agreement that names CoinGecko (7.1), no public statement about it without its
  consent (4.1.7), all data deleted when it ends (10.4). The free access, about five questions a minute, is called
  unsuitable for finished products.
- **Helius**, a Solana provider ([credits](https://www.helius.dev/docs/billing/credits.md),
  [terms](https://www.helius.dev/terms-of-service), dated 28 September 2026). Free: 1,000,000 credits a month, 10 questions a second, one credit for a transaction, old ones
  too. The terms ask for a lawful business purpose; nothing in them was found against showing prices worked out from
  the answers, and no credit is asked for.
- **Alchemy** ([units](https://www.alchemy.com/docs/reference/compute-unit-costs),
  [prices](https://www.alchemy.com/pricing)). Free: 30 million units a month, 40 for a transaction, so 750,000 of them. Its terms speak of internal business purposes.
- **Chainstack** ([prices](https://chainstack.com/pricing/)). Free: 3 million a month, but without old transactions.

**The sum for one server:** 10,000 trades a day are 300,000 questions a month, and one list a minute for a coin 43,200.
Helius's free plan carries about that twice.

## What is still unknown, and what would settle it

- **How many trades HOS has had in all.** 82,410 in its first six days; not counted since. The first reading counts them.
- **Whether a free plan asks for a payment card.** Not on the pages read. Opening an account would show it.
- **Coins with more trades than the plan carries.** The busiest have over 100,000 a day. They need a limit, and a rule for what is
  shown then (below).

## Sources that could not be reached

- `https://www.quicknode.com/pricing`: 404. Wanted: its free plan. Its terms (1 December 2025) end a free plan after 30 days.

## What it means for this project

**Certain:** the chain holds every trade; each can be read; a past hour can be asked for directly; the free public
server is not the place to do it from.

**Judgement calls:**

- **Trades and not readings of the price.** One reading a minute would cost less, but knows no amount and misses what
  happened in between.
- **The same rule for every coin.** A coin is followed for 30 days after somebody last looked at it. Where a coin has
  more trades than a server may ask about, its stretch is told as "not known", never guessed.
- **Nobody is written down.** The server keeps which coins were looked at, and never by whom.

**I am not a lawyer, and this is not legal advice.**
