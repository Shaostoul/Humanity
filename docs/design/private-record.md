# The private record: what you earned, sold and paid

Code: none yet; the Wallet page (`src/gui/pages/wallet.rs`, `web/pages/wallet.html`) gets a tab. Data: `data/records/`
(planned). Status: **the plan, 2027-01-01**. What the record holds comes from the dated finding
`docs/reference/findings/2027-01-01-us-tax-records-for-a-free-software-maker.md`, Findings 1, 5 and 7.

## What it is

Somebody who earns with what they make (a membership, a tip, a commission, a fee in coins) has to be able to say, a year later,
what came in, when, and what it was worth that day. The record is that list. It is for anybody, not for the maker of HumanityOS alone.

- **Its own tab on the Wallet page, "Your record".** No page does this yet, and the public books of a server
  (docs/design/money-page.md) are another thing: those are for everybody to read, this is for nobody but its owner.
- **On the person's own device only, encrypted**, the way the Stuff list is kept (docs/design/stuff.md, section 3). No server ever
  holds it, and no address ever stands beside a name.
- **Nothing is ever deleted by itself.** How long it has to be kept depends on when a coin is sold, so no program can know it. A person
  may delete an entry, after one question.
- **A record, not tax advice.** That one line stands on the tab and in the saved file. The record never says what is owed.
- **Every price can be typed by hand.** Nothing waits for a price service.

## The data

`{ "v": 1, "country": "us", "entries": [ … ] }`, sealed under a key of its own. An entry:

| Field | What it is |
| --- | --- |
| `id` | 32 hex, made on the device |
| `kind` | `in` (something came in), `cost` (something was paid), `sold` (coins sold, swapped or spent), `waiting` (a fee that could be claimed and was not, on a day) |
| `at`, `zone` | The second in UTC, and the minutes the person's clock stood apart from it, so both times can be shown |
| `who` | The service, the shop, the payee. For a private giver no more than needed, and the field says so |
| `what` | What for: an `id` of `data/records/kinds.json` (membership, tip, commission, creator fee, …), so a new kind is a line there |
| `amount`, `unit` | The full amount, before the service's cut, as written ("0.25"), and of what ("USD", "SOL") |
| `cents` | Its value that day in the country's money, in cents |
| `price`, `price_from`, `price_at` | The price used, where it was read, and when. All three empty where the amount is in that money already |
| `cut` | What the service kept, in cents. It counts as a cost |
| `proof` | The number of the statement or of the transfer, or a kept file (rung 4) |
| `gift`, `why` | "Perhaps a gift", and why: what decides it is why the giver gave |
| `from` | For `sold`: the entries the coins came from. Empty means the oldest first |

Amounts of coins are kept as they are written and counted in whole smallest units, never as broken numbers, so that nothing is lost by
rounding. **The country is data:** `data/records/countries.json` names its money, the day its year begins, and the finding with its
date. The United States is the first row.

## The rungs

1. **The list, by hand.** The tab, the three entries a person makes (`in`, `cost`, `sold`), the year's sums, both apps, sealed.
2. **Coins.** `sold` finds the receipts it came from, the oldest first, and shows the gain or the loss; `waiting` with a reminder on
   31 December; both moments of a creator fee (when it could be claimed, and when it was), because which of them counts is open.
3. **"Save for my tax adviser".** One button: a table any spreadsheet opens, a page to read, and the proofs, in one folder.
4. **Proofs.** A statement or a receipt kept with its entry, sealed like the rest.
5. **The price of an hour, looked up.** The question names a coin and an hour, never an address or an amount. CoinGecko is closest to
   what the US tax office accepts, but an app for others has to show its line and needs a user agreement that names it: that is settled first.
6. **Carried between one's own devices**, with the same sealed notes the Stuff list waits for.

## Budgets

A few hundred bytes an entry. Sums are counted when the list changes, never each frame. Nothing goes over the network before rung 5.
