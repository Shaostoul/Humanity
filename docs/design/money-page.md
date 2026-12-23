# The Money page: one address where people see what comes in, what goes out, and what the coin is

**Status:** planned 2026-12-22. The coin checker (step 4) is built, on a branch until the operator has seen it; its
details are in [wallet.md](wallet.md), "Checking a coin". Code it grows from: `src/relay/storage/funding_figures.rs`,
`src/gui/pages/donate_figures.rs`, `src/gui/pages/funding_admin.rs`, `web/pages/donate-figures.js`,
`web/chat/chat-funding-admin.js` (the figures of `docs/design/live-funding.md`);
`src/relay/api_v2_solana.rs` (how a server asks Solana); `web/pages/wallet-app.js` and
`src/gui/pages/wallet.rs`; `data/donate/faq.json` (the coin's notice).

> The operator, 2026-12-22: "What if we just go full crystal clear transparency?" "How could we be
> transparent about this stuff through hos? Maybe not other people's servers but at least mine
> united-humanity.us and public.guide. Then we have to translate that to the app too some how."
> "Let's do that. I want people to be able to got to a single URL and see what's what." "I guess we need
> like an expenses/revenue thing? We could show like, what are recurring costs and a history. Like for
> namecheap."

## One address

`https://united-humanity.us/money` (and `/money` on every server, and in the app). It is not a new page:
it opens the Donate page at its Money part, which grows out of the "This month" card there now (the
no-duplicate-pages rule). Whatever sends `/money` there must work on our servers, on a server that
serves the website itself, and on GitHub Pages, without an nginx change.

From the top, a visitor sees:

1. **Now.** What comes in and what goes out in an ordinary month, and one sentence comparing them.
2. **Costs**, then **income**: one bar for each company or way of giving (next section).
3. **The coin.** What the owner gets from it and holds, with its notice first, then the coin checker's
   facts about it. Its own part, with its own totals.

A server whose owner publishes nothing shows no Money part at all.

### How it looks: bars that open in steps

> The operator, 2026-12-22: "Maybe it could visually be, one bar is for namecheap with the totals. Then
> expanded once it shows the costs coming up. Then expanded again goes into dates/amounts of all the
> transactions?"

| The bar is | It shows |
|---|---|
| Closed | The name, what it comes to in an ordinary month, and the total so far. Its filled length is its share of all costs (or of all income). |
| Opened once | What is coming up: each regular item under that name, its amount, how often, and when it is next due, soonest first. |
| Opened again | Every past payment, newest first, with its date and amount, by month with totals. Corrected lines are marked. |

The numbers are always written, never shown by length or colour alone. A line that belongs to no regular
item still sits under its company. Every step opens by keyboard, touch and screen reader, and a link can
open the page with one bar already open.

## The data

A server's **books**, entered by its owner. Nothing in code names Namecheap, Patreon or HOS.

- **Book**: `{ id, title, note, counts_for_server }`. Two on the operator's servers: running HumanityOS,
  and what Shaostoul gets from the HOS coin. Only books with `counts_for_server` enter "Now" and its
  sentence. A book's `note` is shown above its rows, always (the coin's notice).
- **Regular item**: `{ id, book, name, paid_to_or_by, in_or_out, amount, currency, every: month | year,
  next_due, link, ended }`.
- **Entry** (one line of history): `{ id, book, date, name, in_or_out, amount, currency, usd_then,
  regular_item, note }`. An amount in another currency keeps what it was worth that day.
- **Holding** (a book may have them): `{ what, amount, as_of }`, such as coins held.

Rules:

- **History is what happened, never what was expected.** A regular item never writes its own history.
  When it falls due the owner is offered "Paid" with the usual amount filled in.
- **A published line is never quietly changed.** A correction or a removal keeps the line as it was,
  marked, with the date it was corrected.
- **Signed by the owner's own key**, as a signed object (`docs/design/storage-architecture.md`), so a
  reader's app can check who wrote it. Only a server's owner can publish its books. Two servers with the
  same owner show the same books, written once.
- **Never published by accident.** The editor has a draft and a Publish button that first shows the page
  as others will see it. It warns against names, addresses, order numbers and card numbers, and there is
  no place to attach a receipt.
- These books replace the `funding_figures` lists outright (no compatibility shim before launch), so
  there is one place to write a cost.

**Bringing in a history:** the editor reads a CSV file (date, name, in or out, amount, currency), shows
every line it read, and adds only the lines the owner ticks. A shop's own export is matched by choosing
which column is which.

## The coin checker

In the Wallet, "Check a coin": paste a coin's address and see facts from the blockchain, in plain
words. The coin part of the Money page draws the same facts for the address its owner entered.

| Question | Where the answer is |
|---|---|
| Can someone make more of it? | the mint authority |
| Can someone freeze your coins? | the freeze authority |
| Can its name or picture be changed? | the metadata authorities |
| Can someone take or move your coins, charge a fee on every transfer, or stop transfers? | Token-2022's extensions: permanent delegate, transfer fee, transfer hook, pausable, default account state |
| Who gets the creator fee, and can that change? | the launch site's own fee record (Pump.fun first) |
| How much is there, and how much do the largest holders have? | the supply and the largest accounts, naming a trading pool as a pool |

- **Facts, never a verdict.** No score, no "safe", no buy or sell, no price. Each answer says what it
  means and what it does not rule out. An unknown is shown as unknown, never as a pass.
- **The coin's name is its own claim**: anybody can make a coin with any name, and the page says so.
- **Our server asks Solana, never the reader's browser**, through a new kind of `Read` in
  `api_v2_solana.rs`. The answer is worked out on the server from fixed account layouts.
- Launch sites are rows of data where the layout allows it.

**Built 2026-12-22** as the table says, and with it: whether transfers are possible at all, amounts hidden or shown
larger than held, burning that needs somebody's yes, and deleting the coin. The coin part of the Money page draws a
report with the same two pieces as the Wallet (`src/gui/widgets/coin_facts.rs`, `web/shared/coin-facts.js`). The
largest accounts show only on a server whose owner named a Solana server of their own: Solana's free ones refuse
that question.

HOS is named in words and in one row of data (`disclosures`, `data/coins/known_programs.json`), never in a rule: the
line above the box says who makes this app earns from it, and checking it shows the coin's full notice first.

What it must say about HOS, read from the chain on 2026-12-22 and to be used as its first test: mint,
freeze and name authorities are none; the fee record has one receiver, 100%, a GitHub account; the coin's
maker can no longer change it; Pump.fun still can.

## Kept apart from the project

`docs/reference/findings/2026-12-17-hos-coin-notice.md` is the rule. The coin's part never says the coin
funds, supports or grows with HumanityOS, promises nothing about what fees will pay for, and shows no
price. What was already spent may be recorded as history. **Nothing about the coin goes live before a
dated finding on publishing fee income, holdings and a coin's on-chain facts.**

## Order of work

1. The finding.
2. The books: storage, the signed object, the owner's editor, the Money part in both apps, `/money`.
3. The CSV reader.
4. The coin checker: the mint's own facts and extensions, then the fee record, then the holders. **Built.**
5. The operator sees the whole page filled with sample numbers, then enters and publishes his own.
   **Nobody else enters his figures**, and none of them goes in this repository.

`docs/outreach/for_funders_and_sponsors.md` ("The books, itemized") promises to change when the numbers
do. Once the books are live it points at `/money` in place of its own figures, so they are kept once.

## Checks

A member or an admin who is not the owner cannot publish. A changed line keeps its old text. A server
with no books shows nothing. A yearly bill counts one twelfth in "Now" and its whole amount once in
history. The coin's book never enters the server's totals. A page drawn from a server that sends broken
or huge books stays usable. The checker says "unknown" when Solana does not answer, and names each
dangerous extension on a coin that has it.
