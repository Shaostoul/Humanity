# What does somebody in the US who makes free software have to write down about money and coins they receive?

**Research date: 1 January 2027 (Pacific).** Every page was read on that day; where a page shows its own date, it is given.

**This is general information for anybody in that place. It is not advice to one person,** and it holds nobody's figures,
addresses or circumstances. It is a reading by an AI working on the project, not by a lawyer or a tax adviser.

## The question

Somebody makes free software alone and lives in the United States. Money comes in small streams: membership money (Patreon),
ad shares (X), tips, commissions from shops, and coins, such as the creator fee that a launch site like pump.fun sets aside
from each trade. What counts as income, when, at what value, and what has to be written down?

## Short answer

1. **Coins earned are income, in dollars, at their value when received.** Selling them later is a second event, with a gain or a
   loss counted from that value.
2. **Exactly when a creator fee is "received" is open.** Nothing the IRS or a court has said about such fees was found. The rules
   lean towards "when it could be claimed". A record that holds both moments is right under either reading.
3. **Membership money, ad shares and commissions are income. A tip usually is too.** What decides it is why the giver gave, not
   what the button says.
4. **Payments on account: Friday 15 January 2027** is the last one for 2026, and **Thursday 15 April 2027** the first for 2027,
   the same day the 2026 return is due. They are for people who expect to owe 1,000 dollars or more.
5. **Write each receipt down when it happens,** with its value in dollars and where the price was read. Keep the record at least
   three years after filing, and for coins until three years after the return on which they were sold.
6. **Washington State** taxes the gross income of a business, without a question about profit. Below 125,000 dollars a year it may
   excuse a business from filing. **Registering is another matter, and 12,000 dollars a year is only one of eight reasons for it.** Each is
   enough alone: the kind of business needs a city, county or state endorsement; a name other than the full legal name; employees planned
   within 90 days; sales tax to collect; 12,000 dollars a year; taxes or fees due to the Department; specialty wood products; the nexus
   threshold. **Earning under the name of a project or a pen name is probably such a reason, at any amount** (Finding 6).

## Finding 1: coins received as pay, or as a share of trades

**Sources:** IRS, "Frequently asked questions on digital asset transactions" (last reviewed 29 June 2026),
<https://www.irs.gov/individuals/international-taxpayers/frequently-asked-questions-on-digital-asset-transactions>, and the older
questions on virtual currency (30 June 2026),
<https://www.irs.gov/individuals/international-taxpayers/frequently-asked-questions-on-virtual-currency-transactions>; Revenue
Ruling 2023-14, <https://www.irs.gov/irb/2023-33_IRB>; Notice 2014-21, <https://www.irs.gov/irb/2014-16_IRB>.

- **It is income.** Answer 57: "If you receive property, including digital assets, in exchange for performing services, whether or
  not you perform the services as an employee, you recognize ordinary income."
- **At what value.** Answer 58: "the fair market value of the digital assets, measured in U.S. dollars, when received." The 2023
  ruling goes down to the hour: "as of the date and time the taxpayer gains dominion and control".
- **When it is sold later.** That value becomes the coin's cost (answer 59). Selling it, swapping it for another coin, or paying
  with it is a second event: gain or loss is what came in less that cost. Up to one year held is short-term, longer is long-term
  (answer 50).
- **Paying a network fee with a coin is a small sale too** (answer 97). Moving coins between one's own wallets is not (answer 81).
- **The tax return asks.** One generally answers "Yes" after having "Received digital assets as payment for property or services"
  (<https://www.irs.gov/filing/digital-assets>, 23 December 2026).

### When is a creator fee received: when it can be claimed, or when it is claimed?

**Open.** These are the pieces:

- **The general rule points to "can be claimed".** 26 CFR 1.451-2(a),
  <https://www.law.cornell.edu/cfr/text/26/1.451-2>: income is received "in the taxable year during which it is credited to his
  account, set apart for him, or otherwise made available so that he may draw upon it at any time". But not "if the taxpayer's
  control of its receipt is subject to substantial limitations or restrictions."
- **The IRS's own test for staking rewards** is the "ability to sell, exchange, or otherwise dispose of" them (Revenue Ruling
  2023-14). The Tax Court reached the same end for coins credited to an account on a trading site: *Paschall v. Commissioner*, T.C.
  Memo. 2026-46, 4 June 2026. We read it only through two firms'
  reports, [EY](https://taxnews.ey.com/news/2026-1297-tax-court-confirms-staking-rewards-are-taxable-upon-receipt) and
  [Fenwick](https://www.fenwick.com/insights/publications/paschall-tax-court-memorandum-holds-that-staking-rewards-are-taxable-income-in-pro-se-case-on-erroneous-stipulated-facts).
  Fenwick calls it "non-precedential" and criticises its facts.
- **How pump.fun's fee works, from its own documents.** It waits in a vault kept for the creator, and paying it out is
  "permissionless: anyone can call it for a given creator"
  (<https://github.com/pump-fun/pump-public-docs>, `docs/instructions/COLLECT_CREATOR_FEE.md`). On the newest kind of trade it
  first waits in the trading pool, and "a creator's fee is only in the creator vault after a `sweep_creator_fee`"
  (`SWEEP_FEES.md`).
- **Towards "can be claimed":** it is set apart for one person, who may take it any minute. And since anybody can set off the
  payout, a fee may arrive in the wallet without its owner having done anything.
- **Towards "when claimed":** until somebody sends the transaction, nobody can sell the coins; and no one can value thousands of
  tiny fees trade by trade.
- **Congress has not settled it.** H.R. 10357, a bill on taxing digital assets, reached the House calendar on 31 December 2026 and
  is not law (<https://www.govinfo.gov/bulkdata/BILLSTATUS/119/hr/BILLSTATUS-119hr10357.xml>). Whether it says anything on fees
  like these was not read.

**What makes the two readings meet:** note the unclaimed balance and its dollar value at the end of each 31 December, beside every
claim. If everything is claimed before the year ends, both readings give the same year. They can still give different values.

**The fee comes in the coin the pair trades against, usually SOL, not in the creator's own coin.** So the price needed is mostly
that of SOL.

## Finding 2: income or gift?

**Sources:** 26 U.S.C. 102, <https://www.law.cornell.edu/uscode/text/26/102>; *Commissioner v. Duberstein*, 363 U.S. 278 (1960),
<https://www.law.cornell.edu/supremecourt/text/363/278>; IRS fact sheet FS-2022-20 on crowdfunding,
<https://www.irs.gov/newsroom/money-received-through-crowdfunding-may-be-taxable-taxpayers-should-understand-their-obligations-and-the-benefits-of-good-recordkeeping>;
Publication 525, <https://www.irs.gov/publications/p525>; 26 CFR 1.224-1 (read at ecfr.gov, text of 15 December 2026).

**What decides it.** The law leaves gifts out of income. The Supreme Court says a gift comes from "detached and disinterested
generosity", "out of affection, respect, admiration, charity or like impulses." The IRS adds, for crowdfunding: "without the
contributors receiving or expecting to receive anything in return".

| What comes in | Income or gift | Why |
| --- | --- | --- |
| **Ad shares** (X) | Income | Pay for what one publishes |
| **Commissions** from shops | Income | Publication 525 names "commissions" and "fees" as pay |
| **Membership** (Patreon), with anything in return | Income | A payment for something. The tips rule has the same case: a 5 dollar contribution "required to access H's content" is "a payment for services provided" |
| **Membership with nothing in return** | Open, leaning to income | It is steady support of somebody's work, and givers often expect the work to go on |
| **Tips** to a maker | Usually income | They thank for work. The tips rule treats voluntary money for a free live stream as tips, not as gifts (example 12). A gift from a friend or relative is different |
| **Creator fees** | Income | A share of trades, not anybody's generosity |

- **The careful way:** write all of it down as income, and mark the few that may be gifts with the reason. "Donation" on the button
  does not make it a gift for tax, and a donor cannot deduct money given to a private person (our
  [finding of 4 October 2026](2026-10-04-sponsor-a-can-tax-status.md)).
- **No form does not mean no income.** From 2026, many payers send a form only from 2,000 dollars a year
  (<https://www.irs.gov/instructions/i1099mec>, December 2026 edition), and payment apps only above 20,000 dollars and 200
  payments. "Whether or not you receive a Form 1099-K, you must still report any income on your tax return."
  (<https://www.irs.gov/businesses/understanding-your-form-1099-k>, 21 December 2026)
- **The deduction called "No tax on tips"** covers listed jobs. "Digital Content Creators" are on the list (streamers, podcasters);
  makers of software we did not find there. Tips in coins are out: cash tips "do not include digital assets". So the kind of tip,
  money or coin, has to be in the record.

## Finding 3: business or hobby?

**Sources:** 26 CFR 1.183-2, <https://www.law.cornell.edu/cfr/text/26/1.183-2>; 26 U.S.C. 183, 67(h) and 6017 at the same site;
IRS, self-employment tax (27 November 2026),
<https://www.irs.gov/businesses/small-businesses-self-employed/self-employment-tax-social-security-and-medicare-taxes>.

- **What decides it: whether it is done to make a profit.** "all facts and circumstances" count, and "No one factor is
  determinative". The rule lists nine: a businesslike manner with complete books, expertise, time and effort, hope that assets
  grow in value, earlier successes, the history of income and losses, the size of profits, other income, and personal pleasure.
- **A presumption:** more income than costs in three of five years in a row counts as a business, unless the IRS shows otherwise
  (183(d)). Giving the program away free is not on the list. It does not by itself make the work a hobby.

| | Business | Hobby |
| --- | --- | --- |
| The income | Taxed | Taxed too |
| Costs (server, tools, platform fees) | Taken off first | Not at all: "no miscellaneous itemized deduction shall be allowed for any taxable year beginning after December 31, 2017" (67(h)) |
| Self-employment tax | 15.3% on net earnings, from 400 dollars a year on (6017), on top of income tax | None |
| A loss | Can count against other income, with limits | Cannot |

- **Coins earned in a business count for that tax too:** "subject to self-employment tax" (answer 60).
- **Publication 525 still says** hobby costs may be taken up to the income by people who itemize. The law quoted above says none at
  all. We follow the law; an adviser should confirm.

## Finding 4: payments on account

**Sources:** Publication 505 for 2026, chapter 2, <https://www.irs.gov/publications/p505>; IRS questions on estimated tax (16 October
2026), <https://www.irs.gov/faqs/estimated-tax>; 26 U.S.C. 6654.

- **Who:** generally somebody who expects to owe "at least $1,000 in tax for the current tax year after subtracting your withholding
  and refundable credits", and whose withholding and credits are less than the smaller of 90% of this year's tax and 100% of last
  year's (110% if last year's adjusted gross income was above 150,000 dollars). Self-employment tax counts in the 1,000.
- **Who not:** somebody with no tax liability the year before, who was a citizen or resident all that year, if it had 12 months.

| Day | What |
| --- | --- |
| **Friday 15 January 2027** | Last payment for 2026 (income of September to December) |
| **Sunday 31 January 2027** | Whoever files the 2026 return by then and pays all of it need not make the January payment. We found no promise that this Sunday moves to Monday |
| **Thursday 15 April 2027** | The 2026 return and its tax; first payment for 2027 |
| 15 June, 15 September 2027, 15 January 2028 (a Saturday, so the next working day) | The other payments for 2027 |

- **Income that starts late:** "You don’t have to make estimated tax payments until you have income on which you will owe income tax."
  If the first came after 31 August, 15 January is the only payment for that year.
- **Too late or too little:** a penalty is possible "even if you are due a refund". It grows with time, so late is better than never.
- **Some places have more time after disasters.** In Washington State: Asotin, Chelan, Columbia, Douglas, Ferry, Grant, Okanogan,
  Spokane, Stevens, Whitman and Yakima counties until 31 March 2027, and some tribal lands (IRS notices WA-2026-04 to 06, listed at
  <https://www.irs.gov/newsroom/tax-relief-in-disaster-situations>, with other states). Everywhere else the days above stand.

## Finding 5: what the record holds, and how long it is kept

**Sources:** 26 CFR 1.6001-1; IRS, "How long should I keep records?" (30 June 2026),
<https://www.irs.gov/businesses/small-businesses-self-employed/how-long-should-i-keep-records>, and "What kind of records should I
keep" (3 August 2026); answers 27, 40, 82 and 95 on digital assets; RCW 82.32.070.

The law asks for records "sufficient to establish the amount of gross income, deductions, credits". No form is set; a file on
one's own computer is fine. The fields below are our list, drawn from those pages.

**For each payment received:**

1. Day and time, in UTC and local time.
2. From where: the service, the shop, the contract. For a private giver no more than needed.
3. What for: membership, ad share, tip, commission, creator fee, work done.
4. How much, and in what: dollars, another currency, or which coin and how many.
5. Value in dollars at that time, the price used, where it was read and when.
6. The full amount before the service's own cut, and the cut as a cost of its own.
7. Proof: the statement or form; for a coin the transaction's id and the receiving address.
8. Income or possible gift, and why.

**More for a creator fee:** the time of each claim, who set it off, and the unclaimed balance with its value at the end of 31
December.

**For each coin sold, swapped or spent:** day and time; which receipt it came from; how many; what came in, in dollars; costs. If
nothing says which coins were sold, the oldest in that wallet count as sold first (answer 86).

**Read again later the same day, for the program's rules on coins:** "oldest" in answer 86 is the day one acquired them, "regardless of the
date on which any such units were transferred into the wallet". What a purchase cost includes its fees (answer 56). One year and no more is
short-term, counted from the day after the coins came (answer 50). Coins received as a real gift are no income until they leave, and then the
giver's own cost decides the gain; without papers for it, it is zero (answers 75 and 76).

**For each cost:** day, payee, amount, proof of payment, what it was for.

**How long:** three years from filing as a rule; six if more than a quarter of the income was left out; without end if no return was
filed. What belongs to a coin is kept until the time has run out for the year in which the coin was sold. Washington wants five
years. **So the simple rule for a program: never delete by itself.**

**Keep it private.** An address beside a name shows the world everything that wallet holds. The record belongs on the person's own
device, encrypted, never on a server in readable form.

## Finding 6: a state that taxes gross income: Washington's B&O tax

**Sources:** Department of Revenue, <https://dor.wa.gov/taxes-rates/business-occupation-tax> and its page on filing days
there; RCW 82.04.140, 82.04.290, 82.04.4282, 82.04.4451, 82.32.045; WAC 458-20-101 and 458-20-104, at <https://app.leg.wa.gov>;
"Interim Statement Regarding Bitcoin" (20 August 2019),
<https://dor.wa.gov/laws-rules/interim-statement-regarding-bitcoin-payments-mining-and-investment-income>.

- **What it is:** a tax on "the total income the business earns". Costs are not taken off.
- **Who:** "all activities engaged in with the object of gain, benefit, or advantage" (82.04.140). That is wide, and there is no
  hobby rule like the federal one in it.
- **From what amount:**
  - **12,000 dollars a year:** one of the reasons to register, not the only one. See the list below.
  - **Under 125,000 dollars a year:** the Department "may relieve" a business from filing returns, if it collects no sales tax and
    owes nothing else to the Department. One has to be placed on that status; it does not come by itself.
  - **The rate** for "service and other activities" is 1.5% below 1 million dollars. A credit of up to 160 dollars a month takes that
    to zero up to about 128,000 dollars a year (our sum: 12 times 160, divided by 1.5%). For income of other kinds the credit is
    only 55 dollars a month.
- **When to register.** (Corrected the same day: this finding first named only the 12,000 dollars and sales tax.) The Department's page
  (<https://dor.wa.gov/open-business/apply-business-license>) says to register and get a business license "if you meet any of the
  following conditions":
  1. "Your business requires city endorsements, county endorsements, and state endorsements."
  2. "You are doing business using a name other than your full name legal name." (So printed there.)
  3. "You plan to hire employees within the next 90 days."
  4. "You sell a product or provide a service that requires the collection of sales tax."
  5. "Your gross income is $12,000 per year or more."
  6. "Your business is required to pay taxes or fees to the Department of Revenue."
  7. "You are a buyer or processor of specialty wood products."
  8. "Your business meets Nexus threshold reporting requirements."
- **Registering is not owing.** One can be registered, owe nothing, and be excused from filing returns.
- **The name of a project, or a pen name** (RCW 19.80, <https://app.leg.wa.gov/rcw/default.aspx?cite=19.80&full=true>; WAC 458-02-300):
  - **The rule:** whoever does business in the state "under any trade name must register that trade name" (19.80.010). The chapter names
    no lowest amount.
  - **A trade name** is a name used "to identify the person's business" that "Is not, or does not include, the true and real name" of the
    people behind it, or that hints at others, like "and associates" (19.80.005(4)).
  - **The true and real name** is the surname with a first name or initials. It can also be the name by which somebody "is best known and called in
    the business community", but only "if this is used as that individual's legal signature" (19.80.005(5)).
  - **So (a reading, not a ruling):** tips and memberships taken under a project's name or a pen name are under a trade name, if the work is a
    business. "[Project] by [first name and surname]" includes the real name and looks fine by the law's words. The Department's page is
    stricter: "Any business name you are using that is not your full legal name."
  - **Is it a business?** Here the law means work done "for the purpose of seeking a profit" (19.80.005(1)). That is narrower than the tax's
    "gain, benefit, or advantage". No page read says where a free project with tips stands. The Department can answer that.
  - **The 12,000 dollars do not help then.** That exception also demands that no other license or registration is needed (RCW 82.32.030(2)(d),
    with "license" defined in 19.02.020).
  - **Cost:** 5 dollars for each name, plus the application: 50 dollars for a new business, 10 dollars if it is already open (WAC
    458-02-300 and 458-02-200). So 55 dollars at the first registration, or 15 for a name added later. Endorsements, such as a city's,
    cost extra. These two fees are not paid back. Today a trade name stays
    "registered indefinitely until the owner requests that it be canceled"
    (<https://dor.wa.gov/manage-business/grow-business/register-trade-names>); the law allows the Department to ask for renewals.
  - **Without it:** contracts stay valid, but one cannot sue in the state's courts until it is done (19.80.040). The chapter names no fine.
    What not registering with the Department costs was not looked up.
  - **It protects nothing:** others may still use the name. **It is meant to be seen:** the register exists to
    "disclose the true and real name" behind a trade name, and anybody can search it online. The registration also asks for a postal
    address; whether that is shown to everybody was not looked up. Somebody who keeps the two names apart should ask first.
- **Coins:** the state counts bitcoin received as pay at its dollar value on that day, with "a reliable cryptocurrency pricing
  index" as proof, and says its answers may differ for other coins. Gains of a private person who buys and sells as an investment
  are generally not taxed by it.
- **Gifts:** amounts from "bona fide" donations may be taken off, but not where significant goods or services come in return.
- **Days:** a business that files once a year files by 15 April; one that files every quarter by the end of January, which in 2027 is
  a Sunday, so Monday 1 February.
- **Selling files,** such as 3D models for printing, brings sales tax into it:
  [a finding of its own](2027-01-01-selling-3d-print-files.md).
- **Cities** may have a business tax and licence of their own. Washington's income tax starts only in 2028, above 1 million dollars.

## Finding 7: where the dollar price of an hour may be read

**What the IRS accepts:** the value "as determined by a cryptocurrency or blockchain explorer that analyzes worldwide indices of a
cryptocurrency and calculates the value of the cryptocurrency at an exact date and time." Anything else one must be able to defend
(answer 27, older questions). Where a trading site handled it, the dollar amount that site recorded counts (answer 26). Notice
2014-21 asks for "a reasonable manner that is consistently applied": one source, always the same.

We asked three without an account for the price of SOL in one hour of March 2026:

| Source | The hour came | Terms | Fits a private record? |
| --- | --- | --- | --- |
| **CoinGecko** ([documentation](https://docs.coingecko.com/reference/coins-id-market-chart-range)) | Yes | Read for our [finding of 19 December 2026](2026-12-19-hos-price-card.md): "Powered by Coingecko" has to be shown, and an app for others needs a user agreement that names it. The terms page was blocked today | Yes, with that line. Averages many markets, so closest to the IRS's words |
| **DefiLlama** ([terms](https://defillama.com/terms), 24 June 2025) | Yes | "for personal, non-commercial purposes"; no republishing without permission; 18 or older | For a hobby yes; for a business record doubtful |
| **Kraken** ([price history](https://support.kraken.com/articles/360047124832-downloadable-historical-ohlcvt-open-high-low-close-volume-trades-data), 2 November 2026) | Only about the last 30 days, 720 hours; older hours as files to download | No terms on reuse found | As a check. One market only |

- **Coinbase** also answers, but its terms for price data were not read.
- **The best price is often no price service at all:** if the coin is sold at once, the dollars received are the value.
- **For the app (our judgement):** ask CoinGecko for the one hour needed, show its line, save the number with the source and the time,
  and let the person type a price by hand. The request names a coin and an hour, never an address or an amount.

## Still unknown, and not reached

- **When a claimable creator fee is received** (Finding 1). Settled by a ruling for one person, a court, or the IRS.
- **Whether such a fee is pay, a royalty or something else.** It changes the line on the return, and in Washington the size of the
  credit.
- *Paschall* itself is a PDF file and was not downloaded. CoinGecko's and Coinbase's terms were not read today.
- Not looked at: other states, Washington's tax on capital gains, sales tax, companies instead of one person, people who live abroad.

## What to ask a tax adviser

1. Do I count creator fees when they can be claimed or when I claim them, and at what hour's price? May I use one price a day?
2. Is this a business? From what day, and what belongs to its costs from before it earned anything?
3. Are creator fees pay, royalties or other income, and is self-employment tax due on them?
4. Which of my tips and memberships, if any, are gifts? Does the deduction for tips apply to me?
5. What do I pay by 15 January, and do I file by 31 January instead?
6. What was the cost of coins of my own that I got when the coin was launched?
7. In Washington: does any of the eight reasons apply to me, above all the name I take money under? Under which kind of income do I
   register, and do I ask to be excused from filing? Does my city want a licence?

*General information only. I am not a lawyer or a tax adviser, and this is not legal or tax advice.*
