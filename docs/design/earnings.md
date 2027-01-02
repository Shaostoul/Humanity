# Your earnings: what you earned, paid and sold, on your own device only

Code: `crates/humanity-protocol/src/earnings.rs` (the entries and a year's sums), `src/gui/earnings_store.rs`,
`src/gui/pages/earnings.rs`; `web/pages/earnings.html`, `web/pages/earnings-app.js`, `web/shared/earnings.js`, `web/shared/sealed-list.js`.
Data: `data/donate/income_kinds.json` (the kinds of income, shared with a server's books). Status: **rung 1 built, 2027-01-01**. What the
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
| `kind` | `in` (something came in), `cost` (something was paid), `sold` (coins sold, swapped or spent) |
| `day`, `time`, `zone` | The day and, if known, the time on the person's own clock, and the minutes that clock stood ahead of UTC then, so that both times can be told |
| `who` | The service, the shop, the payee. For a private giver no more than needed, and the field says so |
| `what` | The kind of income, an id of `data/donate/income_kinds.json`. A coin's creator fee is a commission, as everywhere else in the app |
| `amount`, `unit` | The whole amount, before the service's cut, as written ("0.25"), and of what ("USD", "SOL") |
| `worth`, `read_at` | What it was worth that day in US dollars, and where that was read and when. Empty where the amount is dollars already |
| `cut` | What the service kept, in US dollars. It counts as paid |
| `proof` | The number of the statement, the bill or the transfer |
| `gift`, `why` | "Perhaps a gift", and why: what decides it is why the giver gave. For a cost, `why` is what it was for |

Amounts of coins are kept as they are written, never as broken numbers, so that nothing is lost by rounding; the price used is the worth
by the amount. A year is the person's own calendar's.

## The rungs

1. **The list, by hand. Built 2027-01-01**, both apps: the three entries, the year's sums (came in, perhaps gifts, paid, coins sold
   for), sealed on the device.
2. **Coins.** What is sold finds the receipts it came from, the oldest first, and shows the gain or the loss. A fee that could be claimed
   and was not gets an entry of its own, with a reminder on 31 December: when such a fee counts as received is open, so the record
   holds both moments.
3. **"Save for my tax adviser".** One button: a table any spreadsheet opens, a page to read, and the proofs, in one folder. Until then
   the list lives on one device only, and the page cannot make a copy of it.
4. **Proofs.** A statement or a receipt kept with its entry, sealed like the rest.
5. **The price of an hour, looked up.** The question names a coin and an hour, never an address or an amount. CoinGecko is closest to
   what the US tax office accepts, but an app for others has to show its line and needs a user agreement that names it: that is settled first.
6. **Other countries.** Each a line in a data file (its name, its money, the day its year begins) after its own dated finding. With the
   second one the page gets the choice, and the choice is kept with the list. Until then the sums are in US dollars (`MONEY`).
7. **Carried between one's own devices**, with the same sealed notes the Stuff list waits for.

## Budgets

A few hundred bytes an entry. Nothing goes over the network before rung 5.
