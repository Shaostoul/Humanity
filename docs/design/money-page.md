# The Money page: one address where people see what comes in, what goes out, and what the coin is

**Status (checked against the code 2026-12-23; the chart of income by month added 2027-01-01):** step 2, the books, is built: the shape and its rules
(`crates/humanity-protocol/src/server_books.rs`, `server_books_edit.rs`), the server
(`src/relay/storage/server_books.rs`, `src/relay/server_books.rs`), the app (`src/gui/server_books.rs`,
`src/gui/pages/money.rs`, `src/gui/pages/server_settings/books.rs`), the website
(`web/shared/server-books.js`, `server-books-edit.js`, `books-desk.js`, `money-view.js`,
`web/pages/server-settings-books.js`) and `/money` (`web/pages/money.html`). Not built: the CSV reader,
and the place in the coin's book where the coin checker's facts will be drawn is there but empty. Step 4, the coin
checker, is built: a bar of its own under the Money part since 2027-01-01 ([coin-check.md](coin-check.md);
`src/relay/coin_check.rs`, `src/gui/pages/coin_check.rs`, `web/shared/coin-check.js`). The finding behind the coin's part:
[`2026-12-22-publishing-coin-income-and-a-coin-checker.md`](../reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md);
what it changed here is marked "finding".

> The operator, 2026-12-22: "What if we just go full crystal clear transparency?" "How could we be
> transparent about this stuff through hos? Maybe not other people's servers but at least mine
> united-humanity.us and public.guide. Then we have to translate that to the app too some how."
> "Let's do that. I want people to be able to got to a single URL and see what's what." "I guess we need
> like an expenses/revenue thing? We could show like, what are recurring costs and a history. Like for
> namecheap."

## One address

`https://united-humanity.us/money`, and `/money` on every server. It is not a new page: it opens the Donate
page at its Money part, which took the place of the "This month" card (the no-duplicate-pages rule).
`/money#<company>` opens it with that company's bar already open. In the app, which has no addresses, the
Money part is on the Donate page of whichever server it is connected to, with a button down to it at the top.

How it is sent there: `web/pages/money.html` is a page like any other, so our nginx and a server that serves
the website itself find it with no rule of their own, and its script opens `/donate#money` before anything is
drawn (a browser that runs no scripts gets a link). The project's site on GitHub Pages holds no server, so
its `/money` (`docs/website/money.html`) opens the one on united-humanity.us.

From the top, a visitor sees:

1. **Now.** What comes in and what goes out in an ordinary month, and one sentence comparing them.
2. **Each book**, those that count for the server first: its note, its **costs**, then its **income**, one
   bar for each company or way of giving (next section), then what is held. Above the bars of its income stands
   what came in month by month ("Month by month", below).
3. **A coin's book**, last of all. Its notice first, then the coin checker's facts about it, then its own chart
   month by month, then what its owner gets from it, buys, sells, pays to have posted about it, and holds. Its own part, with its own
   totals: never between the ways to give and what giving goes to (the monthly steps and the wishlist, [funding.md](funding.md)), and with nothing from the roadmap in it (finding).
4. **Whose words these are**: the owner typed and signed them, on this day, with this key; the app checked the
   signature, and HumanityOS has not checked the figures.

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
open the page with one bar already open. A company that is both a cost and an income is a bar in each group,
never netted. A bar of money that came in also says what kind it is ("Tips", next section); open, one plain
sentence says what that means. A long list comes in pieces: 25 bars, 50 payments and 5 holdings at a time.

In a coin's book the bars open the same way but have no filled length, since a share of a coin's money means
nothing: one for each way money came in, one for what was bought, one for what was sold, one for **paid
promotions** (closed: what they came to and how many; opened: each one), and one for each other payment.
They are added up in the currency they were paid in, never turned into dollars.

### Month by month: a line for each way money comes in

> The operator, 2027-01-01: "I have to record Pumpfun as income. It has to be taxed. I guess I should list it
> as a source of income inside HumanityOS. We could have like a line chart or whatever that should the monthly
> income?"

In each book, above the bars of its income, a line chart: a month to a step, a line for each name money came in
under, in dollars. A button under it, "Show the numbers", opens the same figures as a table, the newest month
first, with what each month came to together beside its name (there, a phone shows it before the table is moved
sideways). Pointing at a month, or touching it, says every line's figure.

- **Nothing is guessed: 0 or a gap.** A month with no payment is `0` only when the owner says everything is listed
  since before it (`complete_since`, which every book may have since 2027-01-01, not only a coin's) and the month
  was over when the books were written. Otherwise nobody knows, the line stops there, the table shows a dash, and
  one sentence under the chart says what that means. A day inside a month counts from the next month on.
- **The month the books were written in** says "so far".
- **Told apart by more than color.** Each line has a mark of its own shape (a circle, a square, a triangle, a
  diamond, and so on) and its name at its right end. Names that would stand on each other move apart, and a thin
  line leads to them.
- **A line keeps its color** when another way of giving is added: they stand in the order they first paid, and
  take the theme's eight chart colors in turn. The sets for color-blind eyes on the Theme page change them, now
  on the website too (`--chart-1` to `--chart-8`). With more than eight names, the seven that came to most keep a
  line and the rest share the last one.
- **The coin keeps its own chart**, under its own notice, in the currency it came in, one for each currency, under
  the word for what it is ("Commission each month, in SOL"). None of it is added to anything of another book, nothing
  is turned into dollars, and no share of a cost is "covered" by it (the finding of 2026-12-22, "What the page must
  do", 1 and 3). What it was sold for is a trade, not income, and is not in it.
- A book with a single month of income has no chart: its bars say it.

The sums are `income_by_month` (`server_books.rs`, `server-books.js`), held to examples worked out by hand
(`scripts/tests/fixtures/income-by-month-v1.json`). The drawing is `widgets::named_lines` in the app, placed by
`src/gui/pages/money_months.rs`, and `web/shared/named-lines.js` on the website, placed by `money-view.js`.

**Next: a private record for the tax return**, seen only by its owner on their own device: each payment with its day
and hour, amount, currency, worth in dollars at that moment, fee and where it came from, saved as CSV. What a coin paid
can be read from the public chain by the wallet's address. Where the dollar price of that hour comes from, and
whether we may read it, waits for its own dated finding.

## The data

A server's **books**, entered by its owner. Nothing in code names a company, a way of giving or a coin. All of
them are ONE signed object, `server_books_v1`: canonical CBOR inside a signed object
(`docs/design/storage-architecture.md`), written whole each time, so what a reader checks is what the owner
saw. Amounts are decimal words ("19.25"), added up in whole cents or in the currency's own billionths, never
as floating point.

- **Book**: `{ id, title, note, note_in, counts_for_server, coin, covers, complete_since }`. Any number of
  them, in the owner's order. Only books with `counts_for_server` enter "Now" and its sentence. A book's
  `note` is shown above its rows, always, in the same size of type and never behind a click (the coin's
  notice). `note_in` holds it in other languages; where one is missing the original is shown, never nothing
  (finding).
- **A coin's book** is a book with a `coin` (its short name). The rules are held by the server and the reader,
  not only by the editor: it can never count for the server, it must have a note, and it must say in
  `covers` which wallets its figures count (the finding asks this of every figure, so it is written once, for the
  whole book). It holds no regular items: what a coin brings in is never "expected".
- **`complete_since`**, in any book: the owner's word that every line since that day is there, said on the page. It is
  what makes a month with nothing a 0 on the chart.
- **Regular item**: `{ id, book, name, paid_to_or_by, in_or_out, kind, amount, currency, usd_about, every:
  month | year, next_due, link, ended, replaced_by }`.
- **Entry** (one line of history): `{ id, book, date, name, paid_to_or_by, in_or_out, kind, amount, currency,
  usd_then, regular_item, note, link, corrected, replaced_by }`. An amount in another currency keeps what it was
  worth that day. In a coin's book the worth may be left out.
- **A kind of income** (`kind`), on every line of money that came in and on no other (a trade has none). The
  operator, 2026-12-23: "Maybe that's how we should put it on the money sheet then? A commission. Then when we
  have people buying amazon stuff from an in-game terminal from their amazon website we have a place for that
  already." The kinds are data, `data/donate/income_kinds.json`; another kind is one more id there and its two
  lines of words (`books.kind_<id>`, `books.kind_<id>_what`), with no code. The server checks only that an id is
  one, and an app with no words for it says "Another kind of income". Nothing is ever added up by kind, so the
  same word in two books mixes nothing.

  | Kind | What the page says it means |
  |---|---|
  | `tips` | Tips are money somebody chooses to give straight to the owner. |
  | `ads` | Ad income is a share of what advertisers pay for adverts shown with the owner's videos or pages. |
  | `commission` | A commission is a small part of a sale, taken from the sale itself. |
  | `other` | Other income is money that came in some other way. The line's own words say how. |

  What people give through Patreon, GitHub Sponsors, PayPal, Cash App or an address is a **tip** (operator,
  2026-12-23: "Let's go with tips"), on the whole Donate page. The page keeps its name, and a charity is still
  donated to. A coin's creator fee is a commission too, and stays in the coin's book.
- **A trade** is an entry with a `coin_amount` and a `held_after`: both sides are shown, with no profit and no
  value for the holding, and it cannot be saved without the new holding, so the two are published together
  (finding).
- **A paid promotion** is an entry with `promotion` ticked, only in a coin's book: `paid_to_or_by` is the account
  or group it appeared in, `link` the post, and `post_says_paid` the owner's word that the post itself says it was
  paid for. Without that tick the page says so: this list does not replace the words in the post (finding).
  The operator, 2026-12-22, wants to be open about the promotions he has paid for. Beside the name stands:
  "Use the name of the account or group where it appeared. Ask a private person before naming them." The bar
  says it is the owner's own money and no cost of the server.
- **Holding** (a book may have them): `{ id, book, what, amount, as_of, corrected }`, such as coins held. After 31
  days the newest one says how old it is.

**Limits**, held by the server before it keeps a version and by every reader before anything is drawn: 20
books, 200 regular items, 1,500 entries, 200 holdings, 256 KB in all; titles and names 80 characters, a
company 60, a book's note 2,000 in at most 20 languages, a line's note 200, a link 300 and only https.

Rules:

- **History is what happened, never what was expected.** A regular item never writes its own history.
  When it falls due the owner is offered "Paid" with the usual amount filled in.
- **A published line is never quietly changed.** A correction or a removal keeps the line as it was,
  marked, with the date it was corrected. The server refuses a version in which a published line is gone or
  different, so this does not rest on the editor. A line nobody has seen yet can be changed or removed freely.
- **Signed by the owner's own key**, as a signed object (`docs/design/storage-architecture.md`), so a
  reader's app can check who wrote it. Only a server's owner can publish its books: not an admin, not a
  member, and not the owner of a linked server that passes books on. Two linked servers with the same owner
  show the same books, written once. Where they are not linked, the owner opens the editor on the second one,
  finds the newer books waiting there, and presses Publish. A server that changes hands starts with none.
- **Never published by accident.** What the owner writes stays on their own device, sealed (`books/` in the
  app, IndexedDB on the website), and Publish is only under the page as others will see it. The editor warns
  against names, addresses, order numbers and card numbers, and there is no place to attach a receipt.
- **Somebody else's books are their own claim.** On another owner's server the page says that HumanityOS has
  not checked them (finding).
- **Words that read as a promise** are pointed out while a coin's book is being written ("will", "guaranteed",
  "supports" and the rest of the finding's list, `books_admin.watch_words`, one list per language). It is said,
  never enforced: the words are the owner's.
- These books replaced the `funding_figures` lists of `live-funding.md` outright (no compatibility shim before
  launch), so there is one place to write a cost. An older server's database keeps the old column, unread.

**Bringing in a history:** the editor reads a CSV file (date, name, in or out, amount, currency), shows
every line it read, and adds only the lines the owner ticks. A shop's own export is matched by choosing
which column is which.

## The coin checker

Under the Money part, "Check a coin": paste a coin's address and see facts from the blockchain, in plain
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
  it can fall to nothing. No change over a day. Since 2027-01-01 a chart stands there too ([price-chart.md](price-chart.md)).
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
  `coin_check.rs`. The answer is worked out on the server from fixed account layouts.
- **The largest accounts need a Solana server of the owner's own** (`SOLANA_RPC_URL`). Solana's free public
  servers have that question switched off and say they are not meant for public sites (finding, read
  2026-12-22). Without one, the row says "not available on this server". No provider's terms have been
  read yet.
- **No file from Pump.fun's developer repository is copied here**: it has no licence. The layouts are written
  down in our own words, and its website is never read by a program (finding).
- Launch sites are rows of data where the layout allows it.

**Built 2026-12-22** as the table says. The coin part of the Money page draws a report with the same two pieces as
"Check a coin" (`src/gui/widgets/coin_facts.rs`, `web/shared/coin-facts.js`). HOS is named in words and in one row of data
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

### The notice of the coin's book

The words the operator approved on 2026-12-23. They are what he enters as the note of the coin's book, in two
paragraphs; no code holds them. The Donate page's question about HOS (`data/donate/faq.json`) says the same.

> HOS is a meme coin that somebody else made and named after HumanityOS. Some people buy it to show support, so
> here is the difference. A tip on the Donate page goes to Shaostoul, who makes HumanityOS. When you buy HOS,
> almost all of the money goes to whoever sells the coin, and he gets a small commission on the trade: between 5
> and 95 cents of each $100, set by Pump.fun, which calls it the creator fee. He also holds some HOS, so he gains
> when people trade it. That money is his own, and is kept apart from what HumanityOS costs and receives.
>
> Holding HOS doesn't give you a share of HumanityOS, or any claim on its money. You don't need it to have a say,
> either: Shaostoul listens to everyone, coin or no coin. Nothing is promised about the coin, or about how he will
> use the money. He may buy or sell HOS at any time without saying so first. Its price is set by the people who buy
> and sell it, and he is one of them. A few big holders can move it a lot, and it can fall to nothing.

In Chinese, for the same book's note in that language (the sentences of the Chinese Donate page):

> HOS 是一种迷因币，由别人创建，并以 HumanityOS 命名。有些人买它来表示支持，所以在这里说明两者的区别。在捐赠页面给的打赏，归制作 HumanityOS 的 Shaostoul。而购买 HOS 时，几乎所有的钱都归卖出这种币的人，他从这笔交易中得到一小笔佣金：每 100 美元中的 5 到 95 美分，由 Pump.fun 设定，Pump.fun 称之为创建者费用。他也持有一些 HOS，所以别人交易它时他会得利。这些钱归他自己，与 HumanityOS 的花费和收入分开。
>
> 持有 HOS 不会让你拥有 HumanityOS 的份额，也不会让你对 HumanityOS 的钱享有任何权利。你也不需要持有它才有发言权：不管有没有这种币，Shaostoul 都会倾听每个人的意见。对这种币，以及他会怎样使用这些钱，都没有作出任何承诺。他可能随时买入或卖出 HOS，而不会事先说明。它的价格不由他控制，可能跌到零。

The editor will point at "will" and "support" in it (see "Words that read as a promise"). That is only a
pointer: here they promise nothing.

## Order of work

1. The finding. Done 2026-12-22.
2. The books: storage, the signed object, the owner's editor, the Money part in both apps, `/money`. Built
   2026-12-22, a coin's kind of book and its paid promotions included; the kinds of income 2026-12-23.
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
Chinese when the app is in Chinese. A trade cannot be published without its new holding. Money that came in cannot be written without its kind,
every kind that can be chosen has its words, and a coin's commission adds to nothing outside its own part.

Where they are held: the rules of the books in `server_books_tests.rs` and `server_books_edit_tests.rs` of
`crates/humanity-protocol` and in `scripts/tests/server-books-web.test.js`, over the same sample
(`scripts/tests/fixtures/server-books-v1.json` and `server-books-edit-v1.json`); the server's in
`src/relay/storage/server_books_tests.rs` and, between two servers, `src/relay/handlers/server_books_tests.rs`; the
app's copy in `src/gui/server_books_tests.rs` and its pages in `src/gui/pages/money_tests.rs` and
`server_settings/books_tests.rs`; the website's in `scripts/tests/money-web.test.js` and
`books-desk-web.test.js`, in a real browser. Each rule was switched off once in a throwaway copy, and
a test turned red (2026-12-23). Pictures of the app's two pages: the `snapshot_money` test of
`ui_snapshots.rs`; of the website's, `money-page-harness.js`. What came in month by month:
`server_books_month_tests.rs`, `money-by-month.test.js` and the `snapshot_money_months` pictures.
