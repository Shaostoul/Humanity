# Where could a price chart for any Solana coin come from, and may HumanityOS use it?

**Research date: 23 December 2026 (Pacific).** Every page below was read that day, and every count was measured
that day. Price services change their terms without notice: read them again before relying on this.

**I am not a lawyer, and this is not legal advice.** It is a reading of public terms by an AI working on the
project, and nobody qualified has reviewed it.

**On quotations.** This folder asks for the sources' own words. The agent that wrote this may quote one short passage only,
so the terms are told in its words, each with its section number, for a later reader to find and compare.

It builds on [the price-card finding of 19 December](2026-12-19-hos-price-card.md), which compared sources for
today's price, and on [the coin checker's rules of 22 December](2026-12-22-publishing-coin-income-and-a-coin-checker.md).

## The question

The Wallet's coin checker shows what a coin trades for now. The operator, 2026-12-23: "People like the chart
though." A chart needs past prices, for whichever coin somebody checks. Which source can give them, what does it cost,
and what does it ask of us?

## The short answer

**Nothing found is free, open and complete for every coin.** Five were compared, and each fails at something:

| Source | The same for every coin? | What it takes | What it asks of us |
|---|---|---|---|
| (a) Our server's own readings | Yes, from the day the server first reads a coin | one question to Solana an hour for about 30 coins, a small table | nothing |
| (b) The pool's past trades, from Solana | No: only coins with few trades | 186 questions for the list of HOS's trades alone, then one for each price | nothing found, but the free public servers are not meant for finished products |
| (c) GeckoTerminal, under CoinGecko's terms | Nearly: every pool it follows | one question for up to 1,000 points, at most 6 months a question | a visible credit with a link, a user agreement naming CoinGecko, no public statement about CoinGecko without its consent; it can end without notice |
| (d) DexPaprika | Nearly | a free key gives 7 days | a credit, and no commercial use on the free plan |
| (e) DefiLlama | No: it does not know HOS | nothing | personal, non-commercial use only |

**Recommended (a judgement): (a), our own readings**, with (b) once, for coins with few enough trades, as a later step.
Nothing is adopted by this finding.

## Finding 1: our own readings cost almost nothing and start empty

**Source:** measured with the coin checker as built (`src/relay/coin_check.rs`), 2026-12-23.

- One price needs three accounts: the pool, its coins and its money. Solana's `getMultipleAccounts` gives up to 100
  accounts in one question, so one question reads about 30 coins at the same moment. The pool against USDC is needed
  once for all of them.
- One reading an hour is 24 numbers a day for each coin, 8,760 a year.
- **It starts empty.** Nobody can draw what was not read. A chart of a coin nobody had looked at before begins today,
  and must say "since this server first read it" and not "since the coin began".

## Finding 2: Solana keeps past trades, but only one after another

**Source:** measured on Solana's free public server (`api.mainnet-beta.solana.com`), 2026-12-23, on HOS's main pool
(`G6sTPKnF5ACL8gDg9ctq1GzL4k5ponK93mmdEaFN8mvd`), six days after the coin was made.

- There is no question for "what did this account hold last Tuesday". There is a list of the transactions that
  touched it, newest first, 1,000 at a time (`getSignaturesForAddress`), and one question for each transaction
  (`getTransaction`), which carries what the pool held after it.
- The newest 12,000 transactions reached back less than 14 hours. More than half of them (6,753) had failed: they are in the
  list and carry no price.
- Its whole past, from 2026-12-17 15:21 UTC, was 185,531 transactions, 103,121 of them failed: 186 questions, about
  a quarter of an hour at one every few seconds. Half of them came in the coin's first three hours.
- A transaction from the first day came back whole, with the pool's holdings after it, so one price an hour could be picked from
  the list: about 150 more questions for six days.
- **It does not scale to every coin.** (Corrected 2027-01-01: the list can be asked from any transaction on, so an hour of the
  past is about five questions away: [where past prices can come from](2027-01-01-past-prices-of-a-coin.md).) The list
  can only be walked from today backwards, so a coin with a hundred times
  the trades takes a hundred times the questions before its first day is reached.
- What the pool only counts as there ("virtual quote reserves", in PumpSwap) is not among the holdings. It is written in each
  trade's own log, and would have to be read there.

**The limits.** Solana's "Clusters and Public RPC Endpoints"
(<https://github.com/solana-foundation/solana-com/blob/main/apps/docs/content/docs/en/references/clusters.mdx>, last
changed 2026-12-21): 100 questions in 10 seconds for one address, 40 of one kind, 100 MB in 30 seconds. The page
warns that these limits can change and that the public servers are not meant for finished products.

**An open copy of the whole history exists**: Old Faithful (<https://github.com/rpcpool/yellowstone-faithful>, AGPL-3.0,
last changed 2026-12-23). It is a server one runs over archive files. Those files hold every transaction of the chain and not one pool's, so it does not fit a small server.

## Finding 3: GeckoTerminal has the history, and its price is its terms

**Sources:** CoinGecko API Terms of Service, <https://www.coingecko.com/en/api_terms>, which names 5 September 2025 as its latest version
(the version the 19 December finding read, unchanged); its attribution guide,
<https://brand.coingecko.com/resources/attribution-guide> (no date shown); its reference for pool candles,
<https://docs.coingecko.com/reference/pool-ohlcv-contract-address> (no date shown); its plans,
<https://www.coingecko.com/en/api/pricing> (no date shown).

- **What it gives.** Up to 1,000 points and six months in one question. History goes back six months on the Basic plan and to
  September 2021 on dearer ones.
- **The free plan** ("Demo"): 10,000 questions a month, 100 a minute, with a key. The table says that a credit
  is required. Whether an open platform's use counts as commercial is not said there.
- **The credit.** Section 4.3 asks for the words that name CoinGecko as what powers this, easily seen, no smaller than size 10. The
  guide asks for a link, and for the credit to stand near the data.
  A link from a coin's chart to GeckoTerminal leads to a page that offers trading, which the checker's rule 22 forbids.
- **A user agreement.** Section 7.1 asks for a binding user agreement and a privacy policy, which name the API as CoinGecko's
  property. HumanityOS has no sign-up and no such agreement, and everybody who hosts a server
  would need one.
- **Silence.** Section 4.1.7(vi): no "public statements or representations in any mode, media or channel" about CoinGecko without its
  written consent. Documents like this one are public statements.
- **Storage.** Section 6.1 discourages keeping the data, and asks that what is kept be renewed at least every 24 hours.
- **The end.** Section 10.3: it may end the use at any time, without notice and without giving a reason.
- The keyless address, `api.geckoterminal.com`, tells programs in its robots.txt to read only its documentation,
  so it was not asked for a chart.

## Finding 4: DexPaprika's free plan is short and not for commercial use

**Sources:** DexPaprika API Terms of Use, <https://dexpaprika.com/api/terms>, in effect since July 14, 2026; its reference
for pool candles, <https://docs.dexpaprika.com/api-reference/pools/get-ohlcv-data-for-a-pool-pair> (no date shown). It is run by
CoinPaprika sp. z o.o., in Poland.

- History without a key is the last 24 hours, with a free key the last 7 days, and without a limit only on the Pro plan.
  Asked for HOS since 17 December without a key, it refused and asked for one.
- Section 3.6: the free plan is not for commercial use.
- Section 3.10: a credit that names DexPaprika, easily seen.
- Section 6.3: it may end the use without notice.

## Finding 5: DefiLlama does not know small coins, and its data is not open

**Sources:** DefiLlama Terms of Use, <https://defillama.com/terms>, in effect since 24 June 2025; its price address,
`coins.llama.fi`, asked on 2026-12-23.

- For HOS it answered with nothing at all: no price now, no first price, no chart.
- Clause 7 allows personal, non-commercial use, and clause 8 forbids passing the data on without permission.

## What is still unknown, and what would settle it

- **How far back Solana's free servers go.** Six days came back whole. A coin a year old was not tried. Settles with: the
  same count on an older coin. Cost: an hour.
- **What a paid Solana provider would ask.** Some sell a question that returns many trades at once. Their terms were not
  read. Settles with: a comparison of providers, which the largest accounts need too. Cost: a day.
- **Whether CoinGecko would agree to other terms in writing** for an open platform. Settles with: asking. Cost: a letter.
- **Whether a chart of a coin its maker earns from reads as an advertisement.** The 19 December finding left this open for a
  price card. A chart invites it more. Settles with: a lawyer's hour.

## Sources that could not be reached

- <https://www.coingecko.com/en/api_terms> and its pricing page refuse a plain download (403). They were read through another
  way of fetching, which may leave out or shorten passages. Read them in a browser before acting on them.
- GeckoTerminal's own answers for HOS: not asked, because of its robots.txt.

## What it means for this project

**Certain (from the sources and the counts):** no source above gives every coin's whole life for free without conditions. Our own
readings need nobody's permission, and begin when they begin. CoinGecko's terms ask for a user agreement, a link and
silence about CoinGecko.

**Judgement calls:**

- **Our own readings are the best fit**: no company, no credit line, no key, nobody can end them, and each server keeps
  its own. They are honest about their one flaw if the chart says since when it reads.
- **Which coins to keep reading.** The example always, and any coin somebody checked in the last 30 days, once an hour, at
  most a few hundred: the same rule for each. A server writes down which coins were checked, and never by whom.
- **The coordinator's starting rules, against this source:** one plain colour with no red or green, the time of the
  last reading, the source, and the notice in view with it can all be kept. "It opens on the coin's whole life" cannot be
  promised for any coin with this source. "It opens on everything this server has read, and says since when" can.
- **Reading a coin's past once from Solana** could fill in the days before for coins with few trades, HOS among them today. It
  is a step of its own, with its own limit (for example 100 questions, spread over minutes), and the chart must then say
  which part was read afterwards.
- **A gap stays a gap.** When the server was off, the line breaks. It is not joined up.

**I am not a lawyer, and this is not legal advice.**
