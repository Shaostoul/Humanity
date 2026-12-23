# The Money page: one address where people see what comes in, what goes out, and what the coin is

**Status:** planned 2026-12-22. The coin checker (step 4) is built; its details are in [wallet.md](wallet.md),
"Checking a coin". The finding the page waited for is written
([`2026-12-22-publishing-coin-income-and-a-coin-checker.md`](../reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md));
the changes it made here are marked "finding". Code it grows from: `src/relay/storage/funding_figures.rs`,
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
   facts about it. Its own part, with its own totals, after everything else: never between the ways to
   give and the goal, and with nothing from the roadmap in it (finding).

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
  sentence. A book's `note` is shown above its rows, always, in the same size of type and never behind a
  click (the coin's notice). It holds one text per language; where one is missing the original is shown,
  never nothing (finding).
- **Regular item**: `{ id, book, name, paid_to_or_by, in_or_out, amount, currency, every: month | year,
  next_due, link, ended }`.
- **Entry** (one line of history): `{ id, book, date, name, in_or_out, amount, currency, usd_then,
  regular_item, note, link }`. An amount in another currency keeps what it was worth that day.
- **Trade**: `{ id, book, date, bought_or_sold, amount, what, for_amount, for_currency }`. Both sides are
  shown, with no profit and no value for the holding. Adding one asks for the new holding, and the two are
  published together (finding).
- **Paid post**: `{ id, book, date, where, link, paid_amount, paid_currency, says_it_was_paid }`, for
  anyone paid to post about something. The owner is warned when the post itself does not say so: this list
  does not replace the words in the post (finding).
- **Holding** (a book may have them): `{ what, amount, as_of, covers }`, such as coins held. `covers` says
  which wallets it counts. After 31 days it is marked "not updated since".
- **Where the history starts**, one date per book. "Complete since" that date is shown only if the owner
  says it is.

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
- **Somebody else's books are their own claim.** On another owner's server the page says that HumanityOS has
  not checked them (finding).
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
| Can someone take or move your coins, charge a fee on every transfer, or stop transfers? | Token-2022's extensions: permanent delegate, transfer fee, transfer hook, pausable, default account state, non-transferable, permissioned burn |
| Does the amount shown match the amount held, and can the coin itself be closed? | Token-2022's extensions: scaled or interest-bearing amounts, confidential amounts, mint close authority |
| Who gets the creator fee, a creator or the holders, and can that change? | the launch site's own fee record (Pump.fun first) |
| How much is there, and how much do the largest accounts have? | the supply and the largest accounts (at most 20; an account is not a person), naming a trading pool as a pool |
| What is it trading for, and how much money is behind that? | the pool it trades in, or its launch site's first sale |

- **Facts, never a verdict.** No score, no "safe", no buy or sell. Each answer says what it
  means and what it does not rule out, and when it was read. An unknown is shown as unknown, never as a
  pass, and so is an extension the check does not know: new ones are added over time.
- **A price since 2026-12-23**, against the first plan. The operator: "Why not show the current price of the coin?" No
  source forbids it: rule 14's "or price" in the finding is marked as a judgement. It is one plain row, the same for every
  coin, and never stands alone: beside it are the money really in the pool, the time, the pool's own address, and that
  it can fall to nothing. No change over a day, no market value, no chart yet (wallet.md, "Checking a coin").
- **It opens on an example, HOS** (2026-12-23). The operator: "I figure we default to me and explaining what people are
  looking at. Then they can click to search a new CA and the data for the CA comes up." The finding's rules still hold:
  the answers are worked out as for any other coin (14), the line above the box says who earns from the example and
  that it is shown first, with its full notice over the first answer (20), and nothing leads to a place that trades it (22).
- **The same for everybody** (finding). It never looks at the reader's own coins and never says what to do.
  Advice shaped to one person is where the law on advisers begins.
- **It says who made it** (finding): the maker of this app earns from one coin, HOS, and holds some. When
  HOS is checked, its full notice is shown. Both come from the data that holds the notice, not from code.
- **The coin's name is its own claim**: anybody can make a coin with any name, and the page says so.
- **Our server asks Solana, never the reader's browser**, through a new kind of `Read` in
  `api_v2_solana.rs`. The answer is worked out on the server from fixed account layouts.
- **The largest accounts need a Solana server of the owner's own** (`SOLANA_RPC_URL`). Solana's free public
  servers have that question switched off and say they are not meant for public sites (finding, read
  2026-12-22). Without one, the row says "not available on this server". No provider's terms have been
  read yet.
- **No file from Pump.fun's developer repository is copied here**: it has no licence. The layouts are written
  down in our own words, and its website is never read by a program (finding).
- Launch sites are rows of data where the layout allows it.

**Built 2026-12-22** as the table says. The coin part of the Money page draws a report with the same two pieces as
the Wallet (`src/gui/widgets/coin_facts.rs`, `web/shared/coin-facts.js`). HOS is named in words and in one row of data
(`disclosures`, `data/coins/known_programs.json`), never in a rule: the line above the box says that the maker of this
app earns from it, and checking it shows the coin's full notice first. The example, the coin's short name over its address,
the price and the reading again each minute came on 2026-12-23.

What it must say about HOS, read from the chain on 2026-12-22 and to be used as its first test: mint,
freeze and name authorities are none; the fee record has one receiver, 100%, a GitHub account; the coin's
maker can no longer change it; Pump.fun still can.

## Kept apart from the project

`docs/reference/findings/2026-12-17-hos-coin-notice.md` is the rule. The coin's part never says the coin
funds, supports or grows with HumanityOS, promises nothing about what fees will pay for, and shows no
price. (The checker's own price row came on 2026-12-23. The operator asked for it in the checker, so when this part is
built it leaves that answer out, unless he says otherwise.) What was already spent may be recorded as history: single dated lines in the coin's part only,
never as a share of the project's costs "covered", and in the project's own book the same payment is
simply paid by Shaostoul. No promise to announce a sale first: the page says he may buy or sell at any time,
and each trade is added afterwards.

[The finding of 2026-12-22](../reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md)
says both parts may go live, and ends with the list the page must meet ("What the page must do"). **Three
things come before the coin's part is published, and they are Shaostoul's:** reading back his public posts
about the coin for any promise, seeing that every post he paid for says so, and comparing the fees claimed
with the chain.

## Order of work

1. The finding. Done 2026-12-22.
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
dangerous extension on a coin that has it. It also says "a feature this check does not know" for an
extension number it was never taught, and gives the same answer whoever asks. The coin's notice shows in
Chinese when the app is in Chinese. A trade cannot be published without its new holding.
