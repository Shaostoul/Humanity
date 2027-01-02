# Your earnings: what you earned, paid and sold, on your own device only

Code: `crates/humanity-protocol/src/earnings.rs` (the entries and a year's sums), `src/gui/earnings_store.rs`,
`src/gui/pages/earnings.rs`, `src/gui/pages/earnings_save.rs`; `crates/humanity-protocol/src/earnings_tables.rs` (the tables for a tax adviser); `web/shared/earnings-tables.js`, `web/pages/earnings.html`, `web/pages/earnings-app.js`, `web/shared/earnings.js`, `web/shared/sealed-list.js`.
Data: `data/donate/income_kinds.json` (the kinds of income, shared with a server's books). Status: **rungs 1 to 4 built, 2027-01-01**. What the
record holds comes from the dated finding `docs/reference/findings/2027-01-01-us-tax-records-for-a-free-software-maker.md`, Findings 1, 5 and 7.

## What it is

Somebody who earns with what they make (a membership, a tip, a commission, a fee in coins) has to be able to say, a year later,
what came in, when, and what it was worth that day. This page is that list. It is for anybody, not for the maker of HumanityOS alone.

- **A page of its own, in the Stuff category.** No page did this. The public books of a server (docs/design/money-page.md) are another
  thing: those are for everybody to read, this is for nobody but its owner. It was first planned as a tab of the Wallet page; the
  wallet leaves HumanityOS (operator, 2027-01-01), and this takes its place in the menu.
- **On the person's own device only, encrypted**, the way the Stuff list is kept (docs/design/stuff.md, section 3). No server ever
  holds it, and the page tells people never to write an address beside a name.
- **Nothing is ever deleted by itself.** How long it has to be kept depends on when a coin is sold, so no program can know it. A person
  may delete an entry, after one question.
- **A record, not tax advice.** That line stands on the page. The page never says what is owed.
- **Every price is typed by hand.** Nothing waits for a price service.

## The data

`{ "v": 1, "items": [ … ] }`, sealed under a key of its own. An entry is kept **as the person typed it**, half done too. One that is not
right yet counts in no sum, and the page says what it lacks.

| Field | What it is |
| --- | --- |
| `id` | 32 hex, made on the device |
| `kind` | `in` (something came in), `cost` (something was paid), and for coins `bought`, `sold` (or swapped), `moved` (from one of one's own wallets into another) and `waiting` (a fee that could be claimed and was not yet) |
| `day`, `time`, `zone` | The day and, if known, the time on the person's own clock, and the minutes that clock stood ahead of UTC then, so that both times can be told |
| `who` | The service, the shop, the payee. For a private giver no more than needed, and the field says so |
| `what` | The kind of income, an id of `data/donate/income_kinds.json`. A coin's creator fee is a commission, as everywhere else in the app |
| `amount`, `unit` | The whole amount, before the service's cut, as written ("0.25"), and of what ("USD", "SOL") |
| `wallet`, `into` | The person's own name for the wallet the coins are in, and for coins moved the one they went into. Never an address. Empty for somebody with one wallet |
| `worth`, `read_at` | What it was worth that day in US dollars (for coins bought what was paid, fees included), and where that was read and when. Empty where the amount is dollars already |
| `cut` | What the service kept, in US dollars. Of a payment it counts as paid; of a sale it makes the gain smaller |
| `proof` | The number of the statement, the bill or the transfer |
| `files` | The files kept with it, at most 20 of at most 25 MB each: an id and a name. What is in them lies beside the list |
| `gift`, `why` | "Perhaps a gift", and why: what decides it is why the giver gave. For a cost, `why` is what it was for |

Amounts of coins are kept as they are written, never as broken numbers, so that nothing is lost by rounding; the price used is the worth
by the amount. A year is the person's own calendar's.

## Where sold coins came from

The rules are the US tax office's own, read on 2027-01-01 ("Frequently asked questions on digital asset transactions",
<https://www.irs.gov/individuals/international-taxpayers/frequently-asked-questions-on-digital-asset-transactions>):

- **Wallet by wallet, and in each the coins first acquired leave first**, whenever they were moved into it (answer 86). That order holds
  where nobody said before the sale which coins were to go (answer 82); choosing them is not built, and the page says which order it used.
- **Moving coins between one's own wallets is no sale** (answer 81). They take along the day they came and what they had cost. A fee paid
  for it in coins is a small sale of its own (answer 97): an entry for what was paid, in that coin.
- **What they had cost** is what they were worth when they came in (answer 59), or for coins bought the price with its fees (answer 56).
- **More than a year** is counted from the day after they came (answer 50).
- **Coins that came as a gift** have no gain here: what they had cost the giver decides (answer 76), which the record does not know.
- **Nothing is guessed.** When the list does not say where some of the coins came from, the entry says how many and the gain stays open.

Coins are counted in whole parts of a 1,000,000,000th, and every cent an entry was worth goes to one of its pieces, so nothing is lost
or made by rounding.

## The rungs

1. **The list, by hand. Built 2027-01-01**, both apps: the three entries, the year's sums (came in, perhaps gifts, paid, coins sold
   for), sealed on the device.
2. **Coins. Built 2027-01-01**, both apps. What was sold or spent finds the entries it came from and shows the gain or the loss; the
   year tells both, and how much of it is from coins held for more than a year. See "Where sold coins came from" below. A fee that
   could be claimed and was not has an entry of its own. After a year that brought a commission in coins the page asks what was left
   unclaimed on 31 December, until an entry says so ("Nothing was left" is one too): when such a fee counts as received is open, so the
   record holds both moments.
3. **"Save for my tax adviser". Built 2027-01-01**, both apps. One button saves the year shown as one .zip in the downloads folder, never
   over an older one: "Read me first" (the sums and how they were counted), "Everything" (every entry, with what an unfinished one
   lacks) and "Coins sold or spent" (a row for each entry the coins came from: the day they came, the day they left, what they brought,
   what they had cost, the gain, and whether they were held for more than a year). Both apps write the same bytes. The tables are
   plain text that any spreadsheet opens; what a person typed can never run as a formula there. **The file is not encrypted**, since
   somebody else has to read it, and the page says so. It is no copy to restore from: that comes with rung 7.
4. **Proofs. Built 2027-01-01**, both apps. A statement, a receipt or a photo of one is kept with its entry: a copy, sealed with the
   list's own key, on this device only. The original stays where it is. "Save a copy" puts an open copy into the downloads folder,
   "Remove" deletes the kept one after a question, and deleting an entry says that its files go too. The app deletes a kept file only
   once the list was written without it, so a write that failed loses nothing. The file for the tax adviser holds them in a folder
   "Proofs", each with its day in front of its name, and the table of everything names them; one that does not open is told on the
   page and never left out in silence. Its id is sealed in with it, so no kept file can be put in another's place.
5. **The price of an hour, looked up.** The question names a coin and an hour, never an address or an amount. CoinGecko is closest to
   what the US tax office accepts, but an app for others has to show its line and needs a user agreement that names it: that is settled first.
6. **Other countries.** Each a line in a data file (its name, its money, the day its year begins) after its own dated finding. With the
   second one the page gets the choice, and the choice is kept with the list. Until then the sums are in US dollars (`MONEY`).
7. **Carried between one's own devices**, with the same sealed notes the Stuff list waits for.

## Budgets

A few hundred bytes an entry. Nothing goes over the network before rung 5.
