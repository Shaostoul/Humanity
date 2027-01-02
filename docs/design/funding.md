# Funding & Donation System

> **What the Donate page does today (2027-01-01).** Much of this document is the
> original plan and no longer matches the page. In the app and on the website, in this order:
>
> 1. **What giving is for**: nobody should have to live in poverty; people practice what a life
>    needs in a free game, then do it at home with their neighbors (four pictures, from
>    `data/donate/page.json`); one person builds it all day, every day, with AI helping.
> 2. **The ways to give money**, side by side and one size (`data/donate/methods.json`): Patreon
>    first, then GitHub Sponsors, PayPal and Cash App, with the reason there are several: "Use the
>    one you already have. There are several so that no single company can cut the project off."
>    Under them, once for all four: it is a tip to the maintainer personally, and it is not
>    tax-deductible.
> 3. **Giving without money**, just as large: trying it, reporting a problem, translating, code,
>    pictures, guides (`page.json` again), and Give something you made.
> 4. **What giving goes to** (below): what it costs each month, in steps, the wishlist, and a
>    server near you. Then any addresses from `/api/server-info`, and the **Money part** (since 2026-12-22): the books the server's owner writes and signs, with what running the server
>    costs, what comes in and every payment ([money-page.md](money-page.md)). `/money` opens the page
>    there.
> 5. Endorsed charities (`data/donate/charities.json`, empty for now), the questions
>    (`data/donate/faq.json`) and the licences, last and short.
>
> Native and web read the same files (`tests/page_parity_lint.rs`). Until 2027-01-01 the page opened with the licences, Patreon stood alone above
> the other three (`routes.json`, now gone), and "not tax-deductible" was said about five times.
>
> ### What giving goes to (2027-01-01)
>
> The operator, that day: "I feel like we should change it. Like maybe we should be like X per month? We
> could then create a list of everything we need and/or want. We could also work in like a wishlist of
> sorts." It took the place of one goal, "$100,000, Full-time development for 1 year", which dated from
> v0.25.0 and which nobody had set on purpose.
>
> - **What it costs each month** (`data/donate/steps.json`). Each step holds the ones before it. **No
>   amount is ever typed for a step**: it is the sum of its lines on the day it is read
>   (`crates/humanity-protocol/src/giving.rs`, `web/shared/giving.js`, held to one fixture). A line says
>   what is paid, how much, by the month or the year, and which month the figure is from; it may hold a
>   price that is known to change and the day it does, so the card says "About $440 from April 2027" by
>   itself and, when April comes, counts with it. The card shows about what it comes to, to the nearest
>   ten dollars; opened, every line and the exact sum, so anybody can check it.
> - **Two steps have an amount: the bills, and one person full time. No further step is shown**, because
>   nobody has a figure for one, and no price is ever made up.
> - **One person's living** is MIT's estimate for one adult in Washington State, by the operator's wish:
>   "What if we just base the values on official numbers for estimated cost of living in Washington?" MIT
>   is a university, not the government, and the card says so, and that it is not what Shaostoul spends
>   today. **The whole state only, never a county or a town**, which would hint at where a person lives.
>   Whether we may quote it, and how: [finding of 1 January 2027](../reference/findings/2027-01-01-mit-living-wage-figures.md).
> - **What comes in is said only where the server's own books say it** ([money-page.md](money-page.md)).
>   Without them there is no bar at all, not an empty one.
> - **The wishlist** (`data/donate/wishlist.json`): needs and wants, each with why it would help, a picture
>   and a price only where one was read, with its day. What came stands last, with a thank-you. One line
>   under it says that what is bought is used to build HumanityOS, does not become the giver's, earns
>   nothing in the game, and that wishes may change. A wish is a tip with a purpose, never a sale. Nothing
>   on the page asks anybody to send a thing by post (operator, 2027-01-01: "I don't want people sending me
>   old hardware. If they want to test on their end, sure"): testing stands under "Give without money", on
>   the person's own phone or computer.
> - **A wish that opens into its parts** (operator, 2027-01-01, of a dream PC: "Build it out as a single want
>   with expanded info about all the individual parts and other details. That way people know exactly what
>   we're working on and can critique it. We can also add like a top X options for computer case"). One card
>   on the list; its button opens the parts under the cards (`src/gui/pages/wish_parts.rs`,
>   `web/pages/donate-parts.js`; `/donate#dream-pc` opens it at once). `data/donate/parts/<id>.json`, named by
>   the wish's `parts`: what it would change for HumanityOS, each part with why it is that one, its maker's
>   page, its price with the shop and the day it was read, and one cheaper choice or two with what each loses; the
>   cases to choose from; what was looked up so that it all fits, and what nobody has looked up yet. The card
>   and the top say what the parts add up to, and no sum is typed. Every card says that it is a real
>   product, and a line that its maker has nothing to do with HumanityOS (finding of 2027-01-01, real makers' products). It stays a wish: it says "please send no
>   parts", asks "What would you do differently?" with a button to the chat, and no link pays us. The pictures
>   are drawn by `scripts/gen-pc-pictures.js`, the cases to one scale from their makers' measurements. To read
>   the prices again: open each `shop_link`, write the price and the new day in `read`, and run the script.
> - **A server near you** (`data/donate/servers.json`, read from the hosts' own pages:
>   [research](../reference/research/2027-01-01-servers-by-region/README.md)): one card a part of the world,
>   with what a server costs a month there, how many people it holds at the same moment and what that is
>   for each of them. 1,400 people was MEASURED; what the strongest computers could hold is an ESTIMATE
>   and always says so. It says that none of them is rented yet and that anybody may run a server of
>   their own. The smaller computers come first, because a larger one holds no more people today.
> - **Who changes it.** The server's owner, in the app: Server settings, Goal and wishlist. Each wish, step
>   and line is saved by itself (the `giving.*` actions, `src/relay/admin/giving.rs`), so two devices never
>   write over each other. On the website the same actions stand under Every admin action. A list nobody
>   changed is not kept on the server (`/api/giving` says null), so the shipped one shows, translated, and
>   an update of the program brings its newer figures.
>
> **The HOS coin stays a question at the bottom, never a way to give.** Its answer changed on
> 2027-01-01: "He doesn't control its price" became "Its price is set by the people who buy and sell
> it, and Shaostoul is one of them", and "A few big holders can move the price a lot, and it can fall to
> nothing.", because
> somebody who holds and trades a coin has some hold on its price. It also says now that the commission
> reaches him in SOL, not in HOS
> ([finding of 17 December 2026](../reference/findings/2026-12-17-hos-coin-notice.md), Finding 4), and
> works a bit like an affiliate link. It stands in four short
> paragraphs: what it is, how the commission works, what holding it does not give, and what can happen
> to the price. Everything the findings of 17 and 22 December ask for stays in it.
>
> **Sponsor-a-Can was taken out on 2026-12-22.** The operator: "How about we just remove
> sponsor-a-can for now?" From 2026-10-04 a second card had offered the nonprofit
> (https://www.sponsor-a-can.org/donate/), where a gift is tax-deductible. If it comes
> back, the page and the guides say plainly how the maintainer is connected to it. The old
> wording is in this file's history, and its 501(c)(3) status was checked in `docs/reference/findings/2026-10-04-sponsor-a-can-tax-status.md`.
>
> **Checked against the code 2026-12-11:** the identity is Dilithium3 / ML-DSA-65, not
> Ed25519 (the Solana row below said Ed25519 matched it), and the books the
> server's owner writes (2026-12-22) replace "nothing tracks it".

Aggregates multiple funding sources into a single donate page with live progress tracking. Server owner configures goals and addresses; clients query balances client-side.

## Funding Sources (priority order)

| Source | Why | Fees |
|--------|-----|------|
| GitHub Sponsors | Already linked, $5k matching year 1 | 0% |
| Solana (SOL/USDC) | Ed25519 native: the app's wallet key is Ed25519, derived from the recovery phrase's seed under its own label (the identity itself is Dilithium3 / ML-DSA-65; see `docs/reference/cryptography.md`), sub-cent tx fees | ~0% |
| Bitcoin | Largest network, ideological reach | network fee only |
| Stripe (optional) | Credit card fallback for non-crypto users | ~2.9% + 30c |

## Server Config

`/api/server-info` extended with a `funding` block. Stored in `data/server-config.json`, editable by server owner.

```json
{
  "server_name": "United Humanity",
  "owner_key": "abc123...",
  "funding": {
    "sources": [
      { "type": "github_sponsors", "url": "https://github.com/sponsors/Shaostoul" },
      { "type": "solana", "address": "" },
      { "type": "bitcoin", "address": "" }
    ],
    "display_progress": true
  }
}
```

Server reads this file at startup and serves it via the existing `/api/server-info` endpoint. No new endpoints needed.

## Donate Page

**File:** `web/pages/donate.html` + `donate-app.js`

### Wireframe

```
+----------------------------------------------------------+
|  [shell.js nav bar]                          [Donate]     |
+----------------------------------------------------------+
|                                                           |
|   End Poverty. Unite Humanity.                            |
|   Your support funds full-time open-source development.   |
|                                                           |
|   +----------------------------------------------------+ |
|   | [$12,400 of $100,000]  ============----------  12% | |
|   | Full-time development for 1 year                   | |
|   +----------------------------------------------------+ |
|                                                           |
|   +------------------+  +------------------+              |
|   | [GH icon]        |  | [SOL icon]       |              |
|   | GitHub Sponsors  |  | Solana           |              |
|   | [Sponsor btn]    |  | addr... [copy]   |              |
|   | 0% fees, matched |  | [QR code]        |              |
|   +------------------+  +------------------+              |
|                                                           |
|   +------------------+  +------------------+              |
|   | [BTC icon]       |  | [card icon]      |              |
|   | Bitcoin          |  | Credit Card      |              |
|   | addr... [copy]   |  | [Stripe btn]     |              |
|   | [QR code]        |  | (coming soon)    |              |
|   +------------------+  +------------------+              |
|                                                           |
|   --- Breakdown ---                                       |
|   GitHub Sponsors:  $X,XXX/mo recurring                   |
|   Solana wallet:    $X,XXX (SOL + USDC)                   |
|   Bitcoin wallet:   $X,XXX                                |
|                                                           |
|   --- FAQ ---                                             |
|   > What are funds used for?                              |
|     Server costs, full-time development, infrastructure.  |
|   > Is my tip tax-deductible?                             |
|     Not yet. We'll incorporate as 501(c)(3) when          |
|     tips exceed $50k/year.                                |
|   > Do you hold my crypto?                                |
|     No. All crypto tips go directly to the wallet         |
|     addresses shown. Non-custodial, self-custody only.    |
|                                                           |
+----------------------------------------------------------+
```

## Data Aggregation (client-side)

All balance queries happen in the browser. No server-side API keys needed.

```javascript
// donate-app.js

const CACHE_TTL = 5 * 60 * 1000; // 5 minutes
let cachedTotals = null;
let cacheTimestamp = 0;

async function fetchFundingTotals(sources) {
  if (Date.now() - cacheTimestamp < CACHE_TTL && cachedTotals) return cachedTotals;

  const totals = { github: 0, solana: 0, bitcoin: 0, total: 0 };

  // Solana: query via free Helius RPC (100k req/day) or public mainnet RPC
  // Returns SOL balance + SPL token balances (USDC)
  // Convert SOL to USD via CoinGecko free API

  // Bitcoin: query via mempool.space or blockstream.info public API
  // GET https://mempool.space/api/address/{addr}
  // Convert BTC to USD via CoinGecko

  // GitHub Sponsors: no public balance API - manual entry in config
  // or scrape from sponsors page (fragile), or use GraphQL with token

  cachedTotals = totals;
  cacheTimestamp = Date.now();
  return totals;
}
```

### RPC endpoints (free, no API key required)

| Chain | Endpoint | Rate limit |
|-------|----------|------------|
| Solana | `https://api.mainnet-beta.solana.com` | generous |
| Solana | Helius free tier | 100k req/day |
| Bitcoin | `https://mempool.space/api/address/{addr}` | generous |
| Prices | `https://api.coingecko.com/api/v3/simple/price` | 30 req/min |

## Profile Integration

Server owner's profile card (`chat-profile.js`) shows a "Support this project" link when the viewed profile matches `serverInfo.owner_key`.

```
+---------------------------+
| [avatar]  ServerOwnerName |
| Pronouns | Location       |
| Bio text here...          |
|                           |
| [Support this project ->] |  ← links to /donate
| [====------] 12% funded   |
+---------------------------+
```

Logic: fetch `/api/server-info`, check if `profile.public_key === serverInfo.owner_key`, render funding section if match.

## QR Codes

Reuse existing `qrcode.js` (already loaded for chat identity). Generate QR on page load for each crypto address.

## Nav Integration

`shell.js` adds a "Donate" link in the nav bar. Only shown if `/api/server-info` returns a `funding` block.

## Files Changed

| File | Change |
|------|--------|
| `web/pages/donate.html` | New, the Donate page |
| `web/pages/donate-app.js` | New, balance queries, progress bar, QR generation |
| `src/relay/api.rs` | Extend `/api/server-info` to include `funding` from config |
| `data/server-config.json` | New, server owner editable funding config |
| `web/shared/shell.js` | Add conditional "Donate" nav link |
| `web/chat/chat-profile.js` | Add funding section to owner's profile card |

## Privacy

- Blockchain balances are inherently public, no new privacy concern
- The names of people who tip are NOT displayed unless they opt in via a future "wall of supporters" feature
- GitHub Sponsors respects each person's privacy settings

## Legal

- **HumanityOS is not a 501(c)(3)**: a tip to the maintainer is NOT tax-deductible. No tax-deductible way to give is offered (since 2026-12-22, see the note at the top)
- Incorporate when revenue exceeds $50k/year
- **No MSB classification**, non-custodial crypto (wallet addresses displayed, not exchanged or held on behalf of users)
- No securities implications: these are tips, not investments; no tokens issued
