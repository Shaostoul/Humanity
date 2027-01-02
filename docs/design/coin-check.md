# Check a coin

**Files:** `crates/humanity-protocol/src/coin_facts.rs` and `coin_facts/`, `src/relay/coin_check.rs`,
`src/gui/pages/coin_check.rs`, `src/gui/widgets/coin_facts.rs`, `web/shared/coin-check.js`,
`web/shared/coin-facts.js`, `data/coins/known_programs.json`. **Checked against the code 2027-01-01.**

Built 2026-12-22 (step 4 of [money-page.md](money-page.md)). "Check a coin" is a bar on the Donate page, under the Money
part, in both apps and on every server, books or none: paste any coin's address and read, in plain words, what the Solana
blockchain says about who can change it. It needs no key, no sign-up and no unlocking, and shows nothing of the reader's.
It stood on the Wallet page until that page left on 2027-01-01 ([wallet.md](wallet.md)); nothing in it ever needed a wallet.

```
the app or the website -- {"address": ...} --> its server (src/relay/coin_check.rs) --> Solana
       ^                                                       |
       '-- a report: sentences by key, and what fills them <---'  read by crates/humanity-protocol/src/coin_facts/
```

**All reading happens on the server**, in one place for both apps: a report is a list of questions, each with
its answer, a list if there is one, and what the answer means and does not rule out. Every sentence is a key
under `coin_facts.` in `data/i18n/en.json` with the values for its gaps, so each app shows it in the reader's
own language. An app older than its server says so in place of a sentence it does not have.

| Question | Read from |
|---|---|
| What does it call itself? | the coin's own account (Token-2022's metadata) and Metaplex's |
| Can someone make more of it? Can someone freeze your coins? | the coin's own account |
| Can its name or picture be changed? | who may change the name, and who may point the coin at another |
| Does it have special rules built in? | Token-2022's list: taking coins, a fee on every transfer, a program that can refuse one, stopping them all, new accounts that start frozen, coins that cannot be sent, hidden amounts, amounts shown larger or smaller than held, burning that needs somebody's yes, deleting the coin |
| Who gets the creator fee, and can that change? | the launch site's own records: the sale, the pool, the fee record and each receiver |
| How many are there? | the coin's own account |
| Which accounts hold the most? | Solana's list of the 20 largest accounts, and whose each is |
| What is it trading for? (2026-12-23) | the coins and the SOL in the pool it trades in, or in its launch site's first sale; for the dollars, a large pool of SOL against USDC |

**It opens on an example (2026-12-23).** The operator: "Can we default with HOS selected and displaying the ticker?
Anyone can switch to any other CA but, just to showcase how it works", and "I figure we default to me and explaining
what people are looking at. Then they can click to search a new CA and the data for the CA comes up." So the box holds
the example's address, its answers are asked for when the bar is opened (never when the page is), and two lines say
that it is an example and what the answers are. "Check another coin" empties the box and puts the cursor in it; one press
on the box selects the whole address, so a paste replaces it. What a person typed is never replaced. The example is a row
of `data/coins/known_programs.json` (`example`), so a server's owner can name another coin, or none: then the box is empty
and nothing is asked. It is a coin that the maker of this app earns from, and being shown first is an advantage no other
coin has, so the line above the box says both, and the coin's full notice stands over the first answer. That line has two
texts: the one that speaks of an example is used only while the example is that coin. If the reading fails, that is
said under the example's address, and nothing older is shown in its place.

**The coin's short name stands over its address**, with a "$" before it as people write one ("$HOS"). One short word stands
as it is. Anything else is put in quotation marks, so that a hostile name cannot read as this page's words. A coin without
a short name shows none.

**The price (2026-12-23).** It had none at first. The operator: "Why not show the current price of the coin?" No source
forbids it ([the price-card finding](../reference/findings/2026-12-19-hos-price-card.md)); leaving it out had been a
judgement. A price alone misleads, because anybody can set one with a little money. So the row, the same for every coin,
always says beside it:

- **How much money is really there.** The SOL in the pool, less the fees that wait there to be collected. PumpSwap works
  out some prices as if there were more SOL than there is ("virtual quote reserves"): that is in the price, is said in a
  line of its own, and is not counted as money. A place with less than 1 SOL (`price.least_sol`) has no price worth telling.
- **What that means**: every sale pushes the price down, a few trades can push it up, and it can fall to nothing.
- **When it was read, which pool, and the pool's address** with a button that copies it, because anybody can look it up. Of
  several pools the one with the most money is told, and that it is one of several.
- **Dollars** come from a large pool of SOL against USDC, a row of the same file (`price.dollars`): two more accounts in the
  same question, no other service. If it does not answer, holds too little or makes no sense, SOL stands alone and the
  page says so. The website's own SOL price could not serve: each reader's browser asks CoinGecko for it.
- **What it traded for** stands over the answers as a chart since 2027-01-01, where the server's owner named a Solana server
  ([price-chart.md](price-chart.md)). The value of all coins is a choice there, and its hint says that nobody could sell them all for that.
- **Not shown**: a change over a day, what somebody's coins are worth, a colour for up or down.

Only Pump.fun's first sale and PumpSwap's pools against SOL can be read. Anything else is "Not known here", never zero and
never a guess, and so are empty or impossible numbers, a pool whose accounts are not its own, and a coin whose amounts are
shown other than held. Other pools of a coin are found among its largest accounts, so only a server that has that list
sees them.

**What is shown is read again about once a minute** while somebody can see it, and not while the bar is closed, the page is
hidden or the window is put away. The operator: "if it's a live verifiable feed of it? Then aren't we ok?" The time
stands beside the price. The website changes only the lines that differ, so what somebody selected stays selected. When a
reading fails, a line over the answers says so and from when they are.

**What it must never do** ([the plan](money-page.md), "The coin checker", and
[the finding of 2026-12-22](../reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md)):

- **No verdict.** No score, no colour for good or bad or for up or down, no link to buy or sell. The words "safe",
  "risky", "scam" and "verified" are not used. The same address gives everybody the same answer.
- **Never a clean answer over a gap.** What Solana did not answer is "Not known" or "Partly known" beside its
  question. A rule not known here is named by its number on Solana's list, and so is one whose contents are not
  as they should be. A list of rules that breaks off says that there may be more. An account counts only when the
  right program owns it, because anybody can fill an account of their own with anything.
- **No coin is special in the code.** Who here earns from a coin is a row of data (`disclosures` in
  `data/coins/known_programs.json`, naming a sentence): its notice is shown above the answers, which are worked
  out as for any other coin. The line above the box, which says that the maker of this app earns from one coin,
  stands there whatever is checked.
- **A coin's name is a stranger's words.** It is shown on one line, in quotation marks it cannot close, at most
  40 characters, without letters nobody can see, and always as text.
- When it was read and what such a reading cannot tell stand under every report, with a button to report a wrong
  answer (the Bugs page).

**Launch sites and trading pools are rows** of `data/coins/known_programs.json` (the server's own file first, or
the copy built in): a site's name, its programs, and which known layout its records have; a pool's name, and the
program that owns it or the one account that holds its coins. One layout exists, Pump.fun's. A second site with
other records needs a layout in `coin_facts/accounts.rs`. That layout was read from Pump.fun's public documents
(github.com/pump-fun/pump-public-docs, which has no licence, so nothing of it is copied) and checked against live
accounts. Pump.fun's website is never asked: its terms forbid it. Two things its documents say shape the words: an
instruction lets Pump.fun redirect a fee whose record its maker has given up, and a fee can be turned over to
everybody who holds the coin.

**The largest accounts need a Solana server of the owner's own** (`SOLANA_RPC_URL`). Measured on 2026-12-22:
Solana's free public servers refuse that question to everybody. Without one the page says "Not available on this
server" and shows what the coin's own sale and first pool hold, which are read by their addresses. They are
always called accounts, never people: one person can have many.

**What a check costs:** two questions (the coin with its name, sale, fee record, first pool and the pool dollars come from;
then what those point at). On a server with a Solana server of its own, one for the largest accounts, and up to two for
whose they are and what other pools among them hold. A whole report is kept for a
minute, so a coin many people look up at once is asked about once; one with a gap is not kept, and with the Dev
page's "turn off all reuse" nothing is. A check stops waiting after 10 of its 12 seconds and says what it has.
The `coin_check` feature switch (`data/server-config.json`) covers it: on a server that has it off the page says so.
The question is `POST /api/v2/coin/check` with `{"address": "..."}`, answered `{"result": report}`.

**Held by** `crates/humanity-protocol/src/coin_facts/tests.rs` (five real coins as Solana answered on 2026-12-22 and 23,
an invented coin for each dangerous rule, and thousands of broken accounts), `src/relay/coin_check_tests.rs` (the
door, with a stand-in for Solana), `src/gui/pages/coin_check_tests.rs` and
`scripts/tests/coin-check-web.test.js` (both apps drawing the same kept report). No test asks the network.
