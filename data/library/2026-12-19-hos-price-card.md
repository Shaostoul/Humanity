# May HumanityOS show a live price card for the HOS coin in its #crypto channel, and what would it have to say?

**Research date: 19 December 2026 (Pacific).** Every regulation, agency document, terms page and
developer page below was read that day. Each source carries its own date beside it, which is often
older. Price services change their terms and limits without notice, and United States crypto rules
moved several times in 2025 and 2026: if you are reading this later, check the sources again before
relying on it.

**I am not a lawyer, and this is not legal advice.** It is a reading of public sources by an AI
working on the project, and nobody qualified has reviewed it. What the project should do is marked as
a judgement call and kept apart from what the sources say.

This builds on the earlier finding,
[`2026-12-17-hos-coin-notice.md`](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/findings/2026-12-17-hos-coin-notice.md), which settled four things: the
project may name the coin as a disclosure rather than a promotion; the maintainer's creator fee and
holding must be stated next to the coin's name and address, in a way nobody can miss; nothing the
project says may tie the coin to the project's work; and creator fees are taxable income. None of
that is re-argued here. This finding asks only what changes when the project shows the coin's live
price inside its own app.

## The question

May HumanityOS show a live price card for the HOS coin (its name, price, change over 24 hours and a
small chart, like the card X shows for a cashtag) in its #crypto chat channel, below the channel's
description; and if so, what must the card say, and where should the price come from?

The facts behind the question:

- **The coin.** HOS is a meme coin on Pump.fun, on the Solana blockchain, at the address
  `AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpump`. It was created on 17 December 2026 by someone
  else, the Pump.fun user TabbyDirtTrick. It trades mostly in its PumpSwap pool against SOL (pool
  address `G6sTPKnF5ACL8gDg9ctq1GzL4k5ponK93mmdEaFN8mvd`; DexScreener's trading volumes,
  2026-12-19).
- **Who gains from it.** All of the coin's creator fee (the part of every trade Pump.fun sets aside
  for a coin's creator) goes to Shaostoul, who makes HumanityOS; he claimed it through GitHub. He also
  holds some HOS. Both facts are public on the coin's Pump.fun page and are already stated on the
  project's Donate page.
- **The channel.** The operator made a #crypto channel on united-humanity.us whose description
  carries the coin's address. He asked for "a ticker for the linked crypto like X does in posts but,
  like below the description".
- **An earlier decision.** On 18 December 2026, after advice that tying the coin to the project's
  work is the trap the 17 December finding names, he decided against building the coin into the
  software: "Fair. We'll turn it down for now unless something drastically changes in the future that
  we're not thinking of." He has not decided about a price card. He wants the facts written down and
  people's opinions gathered first.

## The short answer

**No source found forbids a price card, and none requires one.** It is a choice, and this document
sets it out so people can weigh it. If a card is built, three things follow:

1. **The notice goes on the card itself,** where nobody can miss it, every time the card appears, on
   phones as well as computers. The FTC wants an online disclosure "unavoidable" and on the same
   screen as the thing it qualifies. The Donate page is a different screen, so its notice does not
   cover a card in #crypto (Finding 1).
2. **The card shows a price and nothing that ties the price to the project's work.** The SEC and
   CFTC's March 2026 interpretation says nothing about showing a coin's price. What can turn a meme
   coin into a security is a promise of work toward profits, judged on all the facts together (Finding
   2). A market price on its own makes no such promise; that reading is a judgement, set out at the
   end.
3. **Our server fetches the price, never the readers' browsers** (the project's own privacy
   requirement, not a legal one), so no outside company learns who reads #crypto. Every source
   compared allows that except Pump.fun's own website, which may not be
   read by a program at all. GeckoTerminal and Jupiter each require a "Powered by" line and more;
   DexScreener requires no credit line but can withdraw access at any time; reading the coin's own
   pool on the Solana blockchain involves no company's API terms that we could find (Findings 3 and
   4). Of these, the pool on the blockchain fits best and DexScreener is the fallback: that is a
   judgement, explained at the end.

Whether a price card sits well with the front page's "no ads, nothing to buy", and with the 18
December decision, is not a legal question. It is for the operator and the community; see "What it
means for this project" and "Have your say".

## Finding 1: the FTC wants the notice on the same screen, unavoidable, and repeated where the claim repeats

**Sources:** 16 CFR Part 255, § 255.0, read through the eCFR versioner API
(https://www.ecfr.gov/api/versioner/v1/full/2026-12-16/title-16.xml?part=255; title 16 current to
2026-12-16; Part 255 last amended 2023-07-26). The FTC's ".com Disclosures: How to Make Effective
Disclosures in Digital Advertising"
(https://www.ftc.gov/business-guidance/resources/com-disclosures-how-make-effective-disclosures-digital-advertising;
dated March 2013, still listed in the FTC's business guidance on 2026-12-19). Both are United States
government works.

The 17 December finding already quoted the rule that a connection such as a share of every trade
"must be disclosed clearly and conspicuously" (§ 255.5(a)). What it did not quote, and what a card
needs, is where the notice must sit.

- § 255.0(f) defines the standard: "For purposes of this part, “clear and conspicuous” means that a
  disclosure is difficult to miss (i.e., easily noticeable) and easily understandable by ordinary
  consumers."
- § 255.0(f), on how it looks: "A visual disclosure, by its size, contrast, location, the length of
  time it appears, and other characteristics, should stand out from any accompanying text or other
  visual elements so that it is easily noticed, read, and understood."
- § 255.0(f), online: "In any communication using an interactive electronic medium, such as social
  media or the internet, the disclosure should be unavoidable."
- § 255.0(f), on everything around it: "The disclosure should not be contradicted or mitigated by, or
  inconsistent with, anything else in the communication."
- .com Disclosures, its overview: "Place the disclosure as close as possible to the triggering claim."
- .com Disclosures, section 1 ("Proximity and Placement"): "A disclosure is more likely to be
  effective if consumers view the disclosure and the claim that raises the need for disclosure (often
  referred to as a “triggering claim”) together on the same screen."
- .com Disclosures, section 4 ("Repetition"): "It may be necessary to disclose information more than
  once to convey a non-deceptive message." And: "Repeat disclosures on lengthy sites and applications,
  as needed."
- .com Disclosures, on phones: "Take account of the various devices and platforms consumers may use
  to view advertising and any corresponding disclosure."

Whether a price card is covered at all turns on § 255.0(b): an "endorsement" is "any advertising,
marketing, or promotional message for a product that consumers are likely to believe reflects the
opinions, beliefs, findings, or experiences of a party other than the sponsoring advertiser".

**Silent:** neither source mentions price tickers, market data or chat channels. Neither says
whether a bare price display is "advertising" or a "promotional message". Applying them here is the
cautious reading: a card showing one coin, put there by the person who earns from its trades.

## Finding 2: the SEC and CFTC say nothing about showing a price; the line is still a promise of work

**Source:** "Application of the Federal Securities Laws to Certain Types of Crypto Assets and Certain
Transactions Involving Crypto Assets", the joint SEC and CFTC interpretation the 17 December finding
cites, 91 FR 13714 (published and effective March 23, 2026), read from
https://www.govinfo.gov/content/pkg/FR-2026-03-23/html/2026-05635.htm. Page numbers are the Federal
Register's. Footnote markers are left out of the quotations; the Federal Register
prints a dash as two hyphens.

- How promotion matters (page 13721): "How an issuer markets and promotes a contract, transaction, or
  scheme is relevant to assessing whether the issuer is offering or selling an investment contract."
- Everything is read together (page 13721): "Whether it would be reasonable for a purchaser to expect
  profits based on representations or promises to engage in essential managerial efforts depends on
  the specific facts and circumstances, taken as a whole, under which those representations and
  promises are made."
- What moves a meme coin's price (page 13719): "Meme coins typically are acquired for artistic,
  entertainment, social, and cultural purposes, and their value is driven by supply and demand,
  rather than any essential managerial efforts of others."
- The creator's reputation alone is not a promise (page 13719): "While the value of a digital
  collectible may be impacted directly or indirectly by the activities or reputation of the
  creator--as may occur with respect to a physical collectible--the creator of a digital collectible
  typically does not make representations or promises to undertake essential managerial efforts from
  which a purchaser would reasonably expect to derive profits."
- Building a community is not managerial effort (footnote 65): "If the creator of a digital
  collectible facilitates network effects, including through the use of a digital collectible, such
  activities do not constitute essential managerial efforts."
- Chat rooms are mentioned once (page 13719): "Nonetheless, meme coin holders may create uses for
  meme coins, such as by limiting access to a chatroom to meme coin holders or whitelisting meme coin
  holders for an airdrop." (#crypto is open to everyone, not limited to holders.)
- Who counts (page 13721): "In contrast, it would not be reasonable for a purchaser to expect profits
  based on representations or promises made by third parties, such as unaffiliated proponents of the
  relevant crypto system or holders of the relevant crypto asset, unless the representations or
  promises are authorized by the issuer and conveyed to purchasers." The release counts "affiliates
  and agents of the issuer or a promoter" as the issuer (footnote 83, quoted in the 17 December
  finding).
- Fraud law is untouched (footnote 88): "This release addresses the scope of representations or
  promises relevant to a reasonable expectation of profits under Howey, and is distinct from and does
  not delineate the scope of other provisions of the Federal securities laws, including the antifraud
  provisions".

**Silent:** the words "ticker" and "chart" do not appear in the release. "Display" appears once,
about the right to display artwork. "Price" appears only about sale prices, royalties and the like,
never about someone showing a coin's market price.

**The older staff statement.** The SEC Division of Corporation Finance's "Staff Statement on Meme
Coins" (https://www.sec.gov/newsroom/speeches-statements/staff-statement-meme-coins, February 27,
2025; "Last Reviewed or Updated: May 5, 2025") is superseded by the
release and, in its own words, "has no legal force or effect". It does not disagree with the release,
and it shows how the staff reasoned:

- Its footnote 9: "For example, if the promoters’ efforts are limited primarily to hyping the meme
  coin on social media and online forums and getting the coin listed on crypto trading platforms, then
  there are not likely to be sufficient indicia to establish that purchasers had a reasonable
  expectation of profits based on the efforts of the promoters."
- Its footnote 3, the statements that usually come with meme coins: "(i) purchasers should not expect
  to profit or generate a return through receipt or ownership of the coins; (ii) no one intends to
  exert any efforts or provide any assistance in bringing about a profit or return for holders of the
  coins; (iii) the coins have no use or functionality; (iv) purchasers may lose all of the money used
  to purchase the coins; and (v) the coins are intended for entertainment purposes only."
- On who is protected: "Accordingly, neither meme coin purchasers nor holders are protected by the
  federal securities laws."
- On fraud: "fraudulent conduct related to the offer and sale of meme coins may be subject to
  enforcement action or prosecution by other federal or state agencies under other federal and state
  laws."

## Finding 3: Pump.fun says nothing new about others showing a coin's data, and its website may not be read by programs

**Sources:** https://pump.fun/docs/terms-and-conditions ("Last Updated: 4 December 2026", the same
version the 17 December finding read); https://pump.fun/docs/fees ("Last Updated: 7 December 2026",
unchanged since then); the list of pages linked from https://pump.fun/docs; and Pump.fun's developer
notes on GitHub, https://github.com/pump-fun/pump-public-docs (last pushed 2026-11-27). Pump.fun's
text is copyrighted, so it is quoted briefly and otherwise described by section number.

- **Nothing about third parties showing a coin's data.** The terms do not address anyone outside
  Pump.fun showing a coin's price. Section 4.6 still asks anyone who makes public statements about a
  coin's creator fees to keep them accurate and not misleading (17 December finding, Finding 4).
- **No reading by programs without permission.** Section 6.1 allows access only through "such
  automated means (including bots) as we expressly permit from time to time". Section 21(h) forbids
  crawlers, bots, scripts and similar tools that access, copy or monitor any part of the Pump
  Platform, except as section 6.1 permits. The terms define the Pump Platform as the interface and
  system through which people use Pump's services.
- **No public price service.** The 28 pages linked from pump.fun/docs on 2026-12-19 include terms,
  fee schedules and feature guides, but no price API and no developer terms.
- **The pool can be read on the blockchain.** Pump.fun's developer notes describe its programs for
  people building on them, including how to work out a PumpSwap pool's price. On pool balances they
  say "integrations only need to do the signed addition and price against the result" (README,
  "PumpSwap Update: Negative Virtual Quote Reserves").
- **The fee is unchanged:** for a graduated coin like HOS the creator fee runs from 0.05% to 0.95% of
  each trade depending on the coin's market value (17 December finding, Finding 4).

## Finding 4: where the price could come from, compared

**Why the server must fetch it.** When a browser fetches something from a company, that company
sees the reader's internet address and when they asked, and often which page they were on. When our
server fetches it, the company sees only the server's address, whoever is reading. So the
requirement is that our server fetches the price and hands it to readers with the channel. All the
sources below allow that, except Pump.fun's website, which allows no automated reading at all.

The four usable routes were tried against HOS on 2026-12-19. DexScreener and GeckoTerminal both
listed the HOS/SOL PumpSwap pool, Jupiter returned a price for the coin, and one read of the pool
through Solana's public endpoint returned it, owned by the PumpSwap program
(`pAMMBay6oceH9fJKBRHGP5D4bD4sWpmSwMn52FMfXEA`).

| Source | Publisher | Terms read | Use in our app | Credit line | Free limit | History for a chart |
| --- | --- | --- | --- | --- | --- | --- |
| Pump.fun website | Bracket Company, Ltd., British Virgin Islands | Terms, 4 Dec 2026 | No: automated reading barred unless Pump expressly permits it; no public API | Not applicable | Not applicable | Not applicable |
| DexScreener API | DEX Screener, Inc., Delaware | API terms, 18 Aug 2023 | Yes, commercial or not; licence can be withdrawn at any time | None found | 300 requests a minute, no key | No: price, and changes over 1, 6 and 24 hours |
| GeckoTerminal API | Gecko Labs Pte. Ltd., Singapore | CoinGecko API terms, 5 Sept 2025 | Yes, with a user agreement naming CoinGecko's property | "Powered by Coingecko" | About 10 calls a minute, in beta | Yes (candles) |
| Jupiter Price API | Jupiter (jup.ag); disputes under Panama law | Licence page, modified 18 Dec 2026 | Doubtful: the licence bars sharing content obtained through the API with others | "Powered by Jupiter" | 0.5 requests a second without a key, for testing | No: current price and 24-hour change |
| The coin's own pool, read on the blockchain | Public data; endpoint run by the Solana Labs organization | Solana's clusters page, source changed 30 Nov 2026 | Yes; no terms of use found for the endpoint | None | 100 requests per 10 seconds per address | Our server's own readings |

**DexScreener.** "API Terms & Conditions",
https://docs.dexscreener.com/api/api-terms-and-conditions ("Last updated: August 18, 2023").
Section 4 says the API "may be used for both non-commercial and commercial purposes". Section 1
makes the licence limited and revocable, and bars using it to build a product that competes with
DexScreener. Section 2 bars reselling the API or otherwise dealing with it for an unauthorised
purpose, including making the API or any portion of it available to third parties. Section 5 lets
DexScreener end access at any time without notice. The API reference, https://docs.dexscreener.com/api/reference (the page said
"Last updated 8 months ago" on 2026-12-19), gives 300 requests a minute for its pair endpoints, with no key, and
returns a price in dollars and the change over several periods. It has no price history endpoint, so
a chart would come from our server's own readings. DexScreener's site terms
(https://docs.dexscreener.com/privacy/terms-and-conditions, April 26, 2025) add nothing about the
API.

**GeckoTerminal.** GeckoTerminal's own terms (https://www.geckoterminal.com/terms-conditions,
"Latest Version: 11 August 2025")
offer its API free of charge, subject to an "API Terms of Service" that links to CoinGecko's. Its API
description (https://api.geckoterminal.com/docs/index.html, version "v2-beta") calls the free service "limited to
approximately 10 calls/minute". CoinGecko's API terms (https://www.coingecko.com/en/api_terms, "Latest Version: 5 Sept
2025")
require displaying "Powered by Coingecko" prominently, in a legible font no smaller than size 10. A
product offered to others must have a binding user agreement and privacy policy that identify the
API as CoinGecko's property and disclaim CoinGecko's liability, among other points. A user of the
API may make no public statement about CoinGecko or its products without CoinGecko's prior written
consent. Caching is discouraged, and a cache should be refreshed at least every 24 hours. CoinGecko's
own documentation tells developers to fetch from a server: "Proxy requests through your backend
instead of calling from the browser" (https://docs.coingecko.com/docs/errors-and-rate-limits). It is the only
service here with price history (candles) ready for a chart.

**Jupiter.** The Price API page (https://developers.jup.ag/docs/price, modified 2026-12-04) returns the current dollar
price and the change over 24 hours for a coin traded in the last 7 days. Without a key it allows 0.5
requests a second, meant for testing; the free plan with a key allows 1 a second. It keeps no
history. The SDK and API Licence Agreement
(https://developers.jup.ag/docs/legal/sdk-api-license-agreement, modified 2026-12-18) calls the licence
"fee-bearing" (clause 2.1). Clause 3.2(d) bars selling, sharing or sublicensing the API or any
content obtained through it to any third party. Clause 8.2 bars disparaging Jupiter or making
negative statements about it. Clause 8.4 requires displaying "Powered by Jupiter", and disputes go to
arbitration under the laws of Panama.

**The coin's own pool, read on the blockchain.** Solana's "Clusters and Public RPC Endpoints" page
(https://solana.com/docs/references/clusters refused automated requests; its source file,
https://github.com/solana-foundation/solana-com/blob/main/apps/docs/content/docs/en/references/clusters.mdx,
was read instead, last changed 2026-11-30). It says the Solana Labs organization
runs a public endpoint for each network, subject to rate limits. On the main network a single
address may make 100 requests per 10 seconds, 40 per 10 seconds for any one kind of request (one RPC
method), and transfer 100 MB per 30 seconds. It warns: "The public RPC endpoints are not intended
for production applications." It also says high-traffic websites may be blocked without notice. No terms of use for
the endpoint itself were found. The pool gives the price in SOL; a price in dollars needs a dollar
price for SOL from somewhere else, such as a second pool of SOL against a dollar stablecoin or a
price oracle, whose terms were not researched. HOS also trades in smaller pools (GeckoTerminal listed
Meteora pools on 2026-12-19), so the PumpSwap pool's price can differ slightly from the blended
prices that price services show.

## Finding 5: what X's cashtag card shows

**Source:** Kraken Support, "X Cashtags" (https://support.kraken.com/articles/x-cashtags, "Last
updated: December 11, 2026"). Kraken describes itself as an official launch partner of X's cashtags in the United States. X's own
help pages refused our requests, so this is a partner's description, not X's.

- What the card is: "tapping a cashtag opens a page with the latest posts and a price chart".
- What it leads to: a button that X labels "Trade", which takes the reader to Kraken to buy the
  asset.

**Not established:** whether X's card carries any notice, and where X's prices come from.

## What is still unknown, and what would settle it

- **Whether a bare price card counts as advertising or an endorsement for the FTC.** Settles with: a
  lawyer's reading or an FTC staff opinion. Cost: a lawyer's hour. A notice on the card meets the
  standard either way, so this matters little if a card is built.
- **Whether the maintainer counts as a "promoter", and so as the issuer, under the March 2026
  release,** when someone else created the coin and he receives its creator fee. Settles with: a
  securities lawyer, or a request to the SEC's Office of Chief Counsel through its online form (free;
  slow). It decides how carefully everything the project says must avoid tying the coin to its work.
  The card itself makes no promise either way.
- **What DexScreener's section 2 means for showing a number taken from its API to readers.** Settles
  with: asking DexScreener at the address in its terms. Cost: a letter.
- **Whether Solana's public endpoint will put up with one server reading once a minute for months,**
  well inside the published limits, and if not, which paid provider's terms fit. Settles with: a
  second comparison of providers. Cost: an hour.
- **Where a dollar price for SOL should come from on the blockchain route.** Settles with: a short
  comparison of a SOL and stablecoin pool against a price oracle, terms included. Cost: an hour.
- **Whether X's cashtag card carries a notice.** Settles with: reading help.x.com in an ordinary
  browser. Cost: minutes.
- **State law** (securities, consumer protection, money transmission) was not researched, as in the
  17 December finding. Settles with: the maintainer's state's securities regulator and attorney
  general pages; a separate finding.
- **What people think.** Settles with: the "Have your say" section below.

## Sources you could not reach

- https://help.x.com/en/resources/glossary (HTTP 403): wanted X's own description of a cashtag and
  any notice on its card. No dedicated X help article on cashtags turned up in a search either.
- https://help.wealthsimple.com/hc/en-ca/articles/49191486667931-How-Smart-Cashtags-on-X-link-to-Wealthsimple
  (HTTP 403): wanted a second partner's description of the card.
- https://solana.com/docs/references/clusters (HTTP 429, twice): the published page. Its source on
  GitHub was read instead.
- https://www.ftc.gov refuses scripted downloads: it served an error page for the .com Disclosures
  PDF and its landing page. The same PDF was read through another fetch route.
- https://apiguide.geckoterminal.com now forwards to CoinGecko's general API documentation. The
  GeckoTerminal API's own description (https://api.geckoterminal.com/docs/index.html) was read
  instead.
- Not attempted: https://solana.com/tos (whether the Solana Foundation's terms cover the public
  endpoint), paid Solana endpoint providers' terms, and price oracles' terms.

## What it means for this project

**Certain (from the sources):**

- No source found forbids a price card, and none requires one.
- The FTC's words point to the notice sitting with the thing it qualifies: same screen, unavoidable,
  readable on phones, not contradicted by anything around it. The Donate page is another screen.
- The SEC and CFTC's interpretation says nothing about displaying a price. It puts the risk in
  promises of managerial effort, judged on all the facts together, and it leaves fraud law where it
  was.
- Pump.fun's website may not be read by a program without its express permission, and it offers no
  price API.
- GeckoTerminal (through CoinGecko's terms) and Jupiter each require a "Powered by" line. CoinGecko
  also requires a user agreement and bars public statements about it without consent. Jupiter's
  licence is fee-bearing, bars sharing content obtained through its API with others, and bars
  negative statements about Jupiter.
- DexScreener allows commercial use and asks for no credit line, but can end access at any time.
- Reading the pool on the blockchain involves no company's API terms that we could find. Solana's
  public endpoint is rate-limited and "not intended for production applications".
- Every source except Pump.fun's website can be fetched by a server, so readers' addresses need not
  reach any of them.
- The front page currently says "No sign-up, no ads, nothing to buy." and "No ads, no email or
  password, no owner." (`data/i18n/en.json`, keys `front_door.facts` and `front_door.welcome_intro`).

**Judgement calls (an AI's reading, not law):**

- **A price on its own is not a promise.** A live market price is a fact about the market, not a
  promise that anyone will work to raise it, so by itself it should not count as a representation of
  managerial effort under the March 2026 interpretation. It also gives the coin no use inside
  HumanityOS, which keeps HOS where the interpretation puts meme coins. The risk is in what sits
  around the card: posts about the project's progress beside it, a remark like "up since our last
  release", or a buy button would start to tie the coin's price to the project's work. That is the
  line the 17 December finding drew.
- **If there is a card, the notice is part of it.** It would be in the same size of type as the
  price, not behind a hover hint or a link, and on every version that draws the card: the website,
  the desktop app and phones. The card's design should not undercut it: no buy button, no hype
  styling, no "trending" badge.
- **The address in #crypto needs the notice whatever is decided.** The 17 December finding's
  judgement was that the coin's address never appears without the notice. If #crypto's description
  carries the address without it, that applies under either option below.
- **Which data source.** Reading the coin's own pool on the blockchain, by our server, is the best
  fit. It is the primary source (the pool where the trades happen), it carries no company's terms,
  credit line or licence that can be withdrawn, and it suits an open-source project. Its costs are a
  little more code (the pool's price is in SOL, so a dollar price needs a second reading) and a chart
  that starts empty until the server has gathered a day of its own readings. If that proves
  impractical, DexScreener is the fallback: free, commercial use allowed, no credit line, but
  revocable at will and unclear on section 2. GeckoTerminal fits only if a chart with history is
  wanted from the first day and CoinGecko's conditions are accepted. Jupiter's licence and Pump.fun's
  website do not fit.

**The two options, set out without a recommendation:**

**(A) No price card.** #crypto keeps the coin's address in its description, and the full notice
stays on the Donate page as it is now.

- For: nothing new to build or look after; nothing in the app that looks like the project promoting
  a coin its maintainer earns from; "No ads" and "nothing to buy" on the front page stay plainly true;
  it matches the 18 December decision not to build the coin into the software; no outside data
  service is involved at all.
- Against: people in #crypto look the price up elsewhere, on sites that do see who they are; X shows
  such cards, so their absence may look odd in a channel about crypto.

**(B) A price card with the notice printed on it.** Below the channel's description: HOS, its price,
its change over 24 hours and a small chart. On the card, in the same size of type, words along these
lines: "Shaostoul, who makes HumanityOS, receives this coin's creator fee (0.05% to 0.95% of every
trade, set by Pump.fun) and holds some HOS. It is not a donation and not an investment in
HumanityOS: nothing is promised and its price can fall to nothing. HumanityOS sells no coin or
token." The price is read by our server from the coin's PumpSwap pool on Solana about once a minute
(with DexScreener as the fallback), and the card says where it came from.

- For: the same kind of card X shows for a cashtag; people see the price without visiting sites
  that log them; the notice reaches everyone who sees the coin in #crypto, which is more disclosure
  than today; no company's credit line or terms.
- Against: new code and a server task kept up for one coin; the project's own app would show the
  live price of a coin whose trades pay its maintainer, which some will read as an ad and as at odds
  with "No ads" and "nothing to buy"; it is a step toward building the coin into the software, which
  was turned down on 18 December; a falling price shown inside the project's app may reflect on the
  project; a coloured 24-hour change may nudge people to trade.

## Have your say

The operator wants people's opinions before deciding. He will post this question as a proposal on
the Governance page, https://united-humanity.us/governance, where people can vote on it. You can also
say what you think in #feedback, https://united-humanity.us/chat#feedback.

Things that would help most: which option you prefer (A, B, or something else) and why; whether a
price card would read to you as an advertisement; and anything this document got wrong, with the
source that shows it.

**I am not a lawyer, and this is not legal advice.**
