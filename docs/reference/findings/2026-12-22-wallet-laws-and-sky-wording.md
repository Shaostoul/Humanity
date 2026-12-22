# The wallet guide, law titles, sky and garden words, checked line by line

**Researched 2026-12-22.** The question: are the lines HumanityOS shows about crypto wallets, a few
laws, the night sky, some garden plants and its own licences true, so that a person who learns from
them or acts on them is not misled?

The list came from the people translating the app into Chinese. They wrote down lines that looked wrong
to them: doubts, not facts. Each was looked up here at a primary or official source before anything
was changed.

**This is not legal advice, not investment advice, and nobody who wrote it is a lawyer or a licensed
adviser.** It records what the sources said on the day they were read.

**How the pages were read.** Every page below was read on 2026-12-22. "No date" means the page shows
none. Quotations are short and exact. Two pages (Circle's terms and the Federal Reserve note) were
first read through a fetching tool and then again as plain text. What the app itself does was read in
its code, and is marked "the code".

## Short answer

- **The wallet guide had the most to fix.** It said nobody can freeze your money (the companies behind
  USDC and USDT can), that USDC is "worth exactly $1" (it fell below 90 cents in March 2023), and that
  the 24 words "double as" a Solana wallet (typed into another app they show an empty wallet and hand
  over your whole identity). It also described sending, which does not work on any HumanityOS app yet.
- **All four law titles were loose or misleading**, and now say what the statute says.
- **Kitsap County's stream buffers grew on 1 April 2025**: 200 feet for streams with fish habitat, where
  our line still said 150 (finding 45).
- **Every doubt about the sky led to a change.** Eleven southern constellations carried the season of
  the northern half of the world.
- **Two official sources disagree about one thing**: which comet has the shortest orbit. The line now
  claims neither (finding 30).
- **Several doubts led to no change**: two food lines were already right, two quest steps have no room
  for a longer button name, and one map note is never shown.

## Findings

"Said" is the line before, "Now" the line since, with the formatting left out; " / " marks a new
paragraph or box. `data/plants.csv` is split on commas, so its lines use dashes.

### A. The wallet guide (`data/wallet/guide.json`)

**1. Who can freeze your money** (`what-is-a-wallet`). Solana's documentation, "Freeze Account" (Solana
Foundation, no date),
https://raw.githubusercontent.com/solana-foundation/solana-com/main/apps/docs/content/docs/en/tokens/basics/freeze-account.mdx:
"Only a mint that still has a freeze authority can freeze token accounts." Solana's own network,
asked on 2026-12-22 (`getAccountInfo`), showed a freeze authority on both the USDC and the USDT mint.
Circle, "USDC Terms" (last updated 15 October 2026), https://www.circle.com/legal/usdc-terms: "Circle
reserves the right to block the transfer of USDC". Tether (December 2023),
https://tether.io/news/tether-introduces-new-policy-to-strengthen-ecosystem-security/: "voluntary
wallet-freezing policy". SOL is not a token with a mint, so it has no such company.

- Said: "Think of a crypto wallet like a bank account that you control completely. No bank, no
  company, no government can freeze it, close it, or take your money."
- Now: "Think of a crypto wallet like a bank account that you hold the key to. Nobody can close it,
  and nobody can move the money in it without your private key. / Some tokens are run by a company,
  and that company can freeze them. The companies behind USDC and USDT can both do this. SOL,
  Solana's own currency, has no company that can freeze it."

**2. Who can see your payments** (`what-is-a-wallet`, `how-to-receive`). Solana RPC documentation (no
date): `getBalance` "Returns the lamport balance for a single account address", and
`getSignaturesForAddress` "Returns confirmed transaction signatures for transactions that reference the
supplied address"
(https://raw.githubusercontent.com/solana-foundation/solana-com/main/apps/docs/content/docs/en/rpc/http/getbalance.mdx
and `getsignaturesforaddress.mdx` beside it). Anyone can ask, with nothing but the address.

- Said: "You share this with people so they can send you money. Safe to share with anyone."
- Now: "You share this with people so they can send you money. Sharing it does not put your money at
  risk, but anyone who has it can look up your balance and every payment in and out."
- Said: "Your address is public and safe to share. It is like giving someone your email address.
  They can send you money, but they cannot take money out. Only your private key can do that."
- Now: "Sharing your address does not let anyone take your money. People can send you money with it,
  but only your private key can take money out. It is not private, though: anyone who has your
  address can look up your balance and every payment in and out."

**3. The 24 words in another wallet app** (`your-hos-wallet`). The code (`web/shared/wallet.js`,
`walletSecretFromSeed`) makes the wallet key with a label of HumanityOS's own,
`hum/ed25519-wallet/v1`. Solana's cookbook, "How to Restore a Keypair from a Mnemonic" (no date), uses
another way, the path "m/44'/501'/0'/0'"
(https://raw.githubusercontent.com/solana-foundation/solana-com/main/apps/docs/content/snippets/examples/cookbook/wallets/restore-from-mnemonic/bip44.mdx).
So the same words give a different address there. The words also rebuild the whole identity.

- Said: "For optional crypto payments, the same 24-word BIP39 recovery phrase also yields an Ed25519
  keypair that doubles as a Solana wallet - a separate key from your chat identity."
- Now: "For optional crypto payments, HumanityOS also makes a Solana wallet key (Ed25519) from the
  same 24-word recovery phrase, in its own way. It is a separate key from your chat identity."

**4. What can be sent, and what works today** (`your-hos-wallet`, `how-to-send`). The code: the Send tab
offers SOL and USDC only, and `sendSPLToken` stops when the receiver has no USDC account yet (Solana,
"Create a Token Account", no date: a token account "can hold units of only one token"). BUG-636 in
[`docs/BUGS.md`](../../BUGS.md), open today, says the website's Wallet page can show no balance and
send nothing; the desktop app's own words (`wallet.send_not_built`) say it cannot send either.

- Said: "You can send and receive SOL (Solana's currency) and any Solana-based tokens (like USDC)"
- Now: "The Send tab is for SOL (Solana's currency) and USDC. Other Solana tokens can arrive at your
  address, but the Send tab cannot send them on / Do not type your 24 words into another wallet app.
  Other Solana wallets make their key from the words in a different way, so you would see a
  different, empty wallet. You would also have given that app your whole HumanityOS identity. / Not
  working yet (22 December 2026): the Wallet page on the website cannot show your balance, and it
  cannot send, swap or stake. The desktop app cannot send either. Money sent to your address is not
  lost, but you cannot move it from HumanityOS until this is fixed, so do not put in money you may
  need."
- Said: "Choose the token (SOL, USDC, etc.)"
- Now: "Choose the token (SOL or USDC)"

**5. Checking the address before you send** (`how-to-send`). The code (`prepareSend` in
`web/pages/wallet-app.js`): the popup shows the first 8 and last 4 characters. MetaMask, "Address
poisoning scams" (page changed 18 December 2026),
https://support.metamask.com/stay-safe/protect-yourself/wallet-and-hardware/address-poisoning-scams:
scammers use "an address that closely resembles one you've used before".

- Said: "Paste the recipient's Solana address into the "Recipient Address" field"
- Now: "Paste the recipient's Solana address into the "Recipient Address" field, then compare the
  whole address, every character, with the one they gave you"
- Said: "Double-check the address and amount in the confirmation popup"
- Now: "Check the amount in the confirmation popup. It shows only the first 8 and last 4 characters
  of the address, and scammers make addresses that look alike at both ends, so do not skip the full
  check in step 2"

**6. The network fee** (`how-to-send`, `how-to-convert-to-usd`). Solana, "Fees" (no date),
https://raw.githubusercontent.com/solana-foundation/solana-com/main/apps/docs/content/docs/en/core/fees/index.mdx:
"a base fee of 5,000 lamports per signature plus an optional priority fee" (5,000 lamports is 0.000005
SOL). `fee-structure.mdx` beside it: "Charged whether the transaction succeeds or fails.", and half of
the base fee is burned.

- Said: "About network fees: Every transaction on Solana costs a tiny fee (about $0.0003, less than
  a penny). This fee goes to the network validators who process your transaction."
- Now: "Sending USDC: the payment fails if the other person's wallet has never held USDC. Ask them
  first. / About network fees: A simple payment on Solana costs 0.000005 SOL, a small fraction of a
  cent. The fee is set in SOL, so its value in dollars moves with the price of SOL, and it is
  charged even if the payment fails. Half goes to the validator (the computer that processes your
  payment) and half is destroyed."

**7. Not allowed everywhere** (`how-to-buy`, `how-to-convert-to-usd`). The People's Bank of China and
seven other bodies, notice 银发〔2026〕42号 (6 February 2026),
https://www.csrc.gov.cn/csrc/c100028/c7614318/content.shtml: "虚拟货币相关业务活动属于非法金融活动。" (business to do
with virtual currency is illegal financial activity), and, of providers abroad:
"境外单位和个人不得以任何形式非法向境内主体提供虚拟货币相关服务。" The guide now tells every reader to check their own law, and
names no country.

- Said: "There are several ways to get crypto into your wallet:"
- Now: "Buying, selling or trading crypto is banned or limited in some countries. Check the law
  where you live first. Read what the Wallet page cannot do yet in section 2 too. / There are
  several ways to get crypto into your wallet:"
- Said: "you need to use an exchange."
- Now: "you need to use an exchange. Selling crypto is banned or limited in some countries, so check
  the law where you live first."

**8. What card services cost** (`how-to-buy`, option C and the tip). MoonPay, "Pricing Disclosure" (no
date), https://www.moonpay.com/legal/pricing_disclosure: "an amount up to 4.5%" and "a minimum MoonPay
fee of up to $3.99". Ramp Network, "What fees are charged when buying crypto?" (no date),
https://support.rampnetwork.com/en/articles/10415-what-fees-are-charged-when-buying-crypto: cards up to
3.9%, or 5.45% in some currencies, with a minimum of up to 2.49 euros, so "low fees" had no ground.
Transak, "Supported Countries" (no date), https://transak.com/global-coverage: "in 52 countries", not
100 or more. On identity, MoonPay (no date),
https://support.moonpay.com/en/articles/389003-kyc-vs-kyb-what-partners-need-to-know: it "is required to
verify each customer's identity directly".

- Said: "without creating an exchange account. They are simpler but may have slightly higher fees."
- Now: "without opening an exchange account. They usually check your identity too. They can cost
  more than an exchange, and some have a minimum fee, which takes a big part of a small purchase.
  Look at the full cost they show before you pay."
- Said: "Transak, supports 100+ countries"
- Now: "Transak, works in some countries only; its website lists them"
- Said: "Ramp Network, low fees, many payment methods"
- Now: "Ramp Network, supports cards and bank transfers"
- Said: "Tip: If you are just starting out, buying a small amount ($10-20) first is a good way to
  learn how it works without risking much."
- Now: "Tip: A small first purchase lets you learn how it works without risking much. Check the fee
  first: some card services charge a minimum of up to about $4, which is a large part of $10 or
  $20."

**9. What an exchange costs** (`how-to-convert-to-usd`). Kraken, "Kraken Fees" (no date),
https://www.kraken.com/app/fees: "Kraken charges a 1% trading fee on instant and recurring trades" and
"a 1.5% fee on custom orders"; small instant trades cost up to $2 instead, and "the price you see
includes a spread".

- Said: "Sending from HumanityOS to exchange: ~$0.0003 (Solana network fee) / Exchange trading fee:
  ~0.5-1% of the amount"
- Now: "Sending from HumanityOS to exchange: 0.000005 SOL, a small fraction of a cent (Solana
  network fee) / Exchange trading fee: each exchange sets its own, so check its fee page first. In
  December 2026 Kraken listed 1% for an instant trade and 1.5% for a custom order. The price you are
  offered can also be a little worse than the market price"

**10. "Worth exactly $1"** (`how-to-swap`). Circle's terms, as above: Circle "does not guarantee" that
one USDC "will always equal 1 USD ($1) on other platforms". Board of Governors of the
Federal Reserve System, FEDS Notes, "Primary and Secondary Markets for Stablecoins" (23 February 2024),
https://www.federalreserve.gov/econres/notes/feds-notes/primary-and-secondary-markets-for-stablecoins-20240223.html:
"reaching lows of under 90 cents and recovering over the course of three days". The translators' figure
of $0.88 was not found there, so it is not used. "Good for saving money" was advice, and is gone.

- Said: "A stablecoin worth exactly $1. It does not go up or down in price like SOL does. Good for
  saving money without price swings."
- Now: "A stablecoin made to stay close to $1. That is not promised: in March 2023 it fell below 90
  cents and took about three days to recover. Its company, Circle, can freeze it."
- Said: "Another stablecoin worth $1, similar to USDC."
- Now: "Another stablecoin made to stay close to $1. Its company, Tether, can freeze it too."
- Said: "If you have SOL but want something that does not change in price, you can swap SOL for
  USDC. Or if you have USDC and want SOL (to stake it or pay fees), you swap the other way."
- Now: "If you have SOL but want a token made to stay close to $1, you can swap SOL for USDC. Or if
  you have USDC and need SOL (to pay network fees, for example), you swap the other way."

**11. Jupiter and slippage** (`how-to-swap`). Jupiter, "Get Quote" (changed 22 December 2026),
https://developers.jup.ag/docs/swap/v1/get-quote: "outAmount is the best output amount after deducting
AMM fees and platform fees." "The most popular" and "less than 0.3%" had no source and are gone. The code
(`executeSwap`) asks for a new price after Confirm Swap, so the limit counts from that one.

- Said: "HumanityOS uses Jupiter, the most popular Solana token exchange. It finds the best price
  across many exchanges automatically. Swap fees are very small (usually less than 0.3%)."
- Now: "HumanityOS uses Jupiter, a service that compares prices across many Solana exchanges. The
  exchanges' own fees are already taken off the amount you are shown. The network fee is extra."
- Said: "Prices can change slightly between when you click "Swap" and when the transaction
  completes. Slippage tolerance sets the maximum price change you will accept. The default 0.5%
  works well for most swaps."
- Now: "Prices can move while a swap goes through. Slippage tolerance is how far you will let the
  price move against you. HumanityOS gets a fresh price when you press Confirm Swap, and the limit
  counts from that fresh price, not from the one you saw before, so you can get less than you were
  shown. If the price moves further than your limit, the swap is stopped and you keep what you had,
  though the network fee may still be charged. The limit starts at 0.5%, and you can change it."

**12. Losing the phrase and the device** (`backup-and-security`). The app has two other ways back, an
encrypted backup file and trusted people (`data/library/what_is_protected.md`,
[`recovery-through-trusted-people.md`](../../design/recovery-through-trusted-people.md)).

- Said: "If you lose your recovery phrase AND your device, your funds are gone forever. There is no
  "forgot password" button. No company can recover it. This is the trade-off for having a wallet
  that nobody can freeze or censor."
- Now: "If you lose your recovery phrase AND your device, and you have no encrypted backup file and
  have not set up trusted people, your funds are gone forever. There is no "forgot password" button.
  No company can get them back for you. This is the price of being the only one who holds the key."

### B. Law titles (`data/laws/laws.json`; ids and summaries unchanged; one summary: finding 45)

**13. Month-to-month tenants.** RCW 59.18.200 (Washington State Legislature),
https://app.leg.wa.gov/RCW/default.aspx?cite=59.18.200: "written notice of 20 days or more", "given by
the tenant to the landlord". So the tenant gives the notice. RCW 59.18.260(2),
https://app.leg.wa.gov/RCW/default.aspx?cite=59.18.260: "No deposit may be collected by a landlord
unless the rental agreement is in writing". That is narrower than "written rental terms required". RCW
59.18.650 says a landlord needs one of its listed causes.

- Said: "Month-to-month tenants get 20 days to give notice; written rental terms required"
- Now: "Month-to-month tenants must give 20 days' written notice; a rental with a deposit must be in
  writing"

**14. Cannabis.** RCW 69.50.4013(3)(a), https://app.leg.wa.gov/RCW/default.aspx?cite=69.50.4013: "by a
person 21 years of age or older", up to the amounts in RCW 69.50.360(3). RCW 69.50.445(1),
https://app.leg.wa.gov/RCW/default.aspx?cite=69.50.445: no opening or consuming "in view of the general
public or in a public place". What is banned in public is opening and using it, not having it.

- Said: "Cannabis: legal to possess, not in public"
- Now: "Cannabis: small amounts are legal from age 21, but not to open or use in public"

**15. The right to vote.** National Archives, "The Constitution: Amendments 11-27" (no date),
https://www.archives.gov/founding-docs/amendments-11-27. 26th: "who are eighteen years of age or older";
15th: "on account of race, color, or previous condition of servitude"; 19th: "on account of sex".

- Said: "Right to vote regardless of race, sex, or age 18+"
- Now: "Right to vote from age 18, regardless of race or sex"

**16. Assault.** RCW 9A.36.041 does not define the word; the courts do. *State v. Sanchez-Radilla*, No.
59912-1-II (Washington Court of Appeals, Division II, 7 April 2026, published),
https://www.courts.wa.gov/opinions/pdf/D2%2059912-1-II%20Published%20Opinion.pdf: "We recognize three
common law definitions of assault". They are an unlawful touching, an attempt to injure, and "putting
another in apprehension of harm". The title named only the first.

- Said: "Assault is a crime (any unwanted harmful or offensive touching)"
- Now: "Assault is a crime (harmful or offensive touching, trying to hurt someone, or making them
  fear harm)"

### C. Outside help and a graphics note

**17. Benefits.gov** (`data/external/catalog.json`). US Department of Labor (7 August 2024),
https://www.dol.gov/newsroom/releases/oasam/oasam20240807: "Benefits.gov will shutter in September
2024". The old address now leads to https://www.usa.gov/benefit-finder (changed 18 December 2026).

- Said: "Benefits.gov"
- Now: "Benefit finder (USA.gov)"

**18. "water_fft is the float"** (`data/gui/graphics_presets.json`, `minimum`). The code
(`src/engine/low_impact.rs`, `src/engine/frame_env_publish.rs`): floating things use the same waves that
are drawn.

- Said: "the water waves (water_fft is the float)"
- Now: "the water waves (water_fft: floating things ride the same waves that are drawn)"

### D. The sky (`data/constellations.json`)

**19. Seasons.** `season` is when a constellation stands highest in the evening, and "(S)" marks the
southern half of the world. The day each one's stars cross their highest point at 9 in the evening was
worked out from the app's own star positions (`data/constellations.geojson`): Tucana 29 October,
Phoenix 21 November, Grus 13 October, Fornax 17 December, Sculptor 5 November, Horologium 22 December
(on the line between spring and summer), Microscopium 22 September, Indus 23 September: southern
spring. Centaurus 24 May and Musca 14 May: southern autumn. Telescopium 13 August: southern winter.
Astronomy magazine agrees on the first (November 2026),
https://www.astronomy.com/observing/november-2026-whats-in-the-southern-hemisphere-sky-this-month/:
"Look high in the south on any November evening".

- Said: "Autumn (S)" on Tucana, Phoenix, Grus, Fornax, Sculptor, Horologium, Microscopium and Indus;
  "Spring (S)" on Centaurus and Musca; "Summer (S)" on Telescopium
- Now: "Spring (S)" on the eight; "Autumn (S)" on the two; "Winter (S)" on Telescopium

**20. Norma.** NSF NOIRLab (no date), https://noirlab.edu/public/education/constellations/norma/: "Norma
represents a carpenters square."

- Said: "The Square, A carpenter's level."
- Now: "The Square, A carpenter's square."

**21. Beta Pictoris.** NASA (19 February 2015),
https://science.nasa.gov/missions/hubble/hubble-gets-best-view-of-a-circumstellar-debris-disk-distorted-by-a-planet/:
"the only directly imaged debris disk that has a giant planet".

- Said: "famous for its protoplanetary disk."
- Now: "famous for its debris disk."

**22. Helix Nebula.** NASA, Caldwell 63 (no date),
https://science.nasa.gov/mission/hubble/science/explore-the-night-sky/hubble-caldwell-catalog/caldwell-63/:
"one of the nearest planetary nebulae to Earth".

- Said: "Helix Nebula (NGC 7293, nearest planetary nebula)"
- Now: "Helix Nebula (NGC 7293, one of the nearest planetary nebulae)"

**23. Omega Centauri.** NSF NOIRLab (no date),
https://noirlab.edu/public/education/constellations/centaurus/: "the largest and most luminous globular
cluster in the Milky Way".

- Said: "Omega Centauri (largest globular cluster)"
- Now: "Omega Centauri (largest globular cluster in the Milky Way)"

**24. Tarantula Nebula.** NASA (6 September 2022),
https://science.nasa.gov/missions/webb/a-cosmic-tarantula-caught-by-nasas-webb/: "the largest and
brightest star-forming region in the Local Group". ESA's page uses the same words.

- Said: "Tarantula Nebula (30 Doradus, most active star-forming region known)"
- Now: "Tarantula Nebula (30 Doradus, largest and brightest star-forming region in the Local Group)"

**25. Achernar.** ESO, release eso0316 (11 June 2003), https://www.eso.org/public/news/eso0316/, is
titled "Flattest Star Ever Seen". That was the record in 2003; whether it still holds was not settled.

- Said: "Achernar (flattest known star, spins so fast it bulges)"
- Now: "Achernar (one of the flattest stars known, spins so fast it bulges)"

**26. Shaula.** Tango and others (12 May 2006), https://arxiv.org/abs/astro-ph/0605311: "The triple
system HD158926 (lambda Sco)". Lambda Scorpii is Shaula.

- Said: "Shaula (binary system)"
- Now: "Shaula (triple star system)"

### E. The solar system (`data/star_systems/sol.json`)

**27. Mimas.** NASA (no date), https://science.nasa.gov/saturn/moons/mimas/: "It is not quite big enough
to hold a round shape".

- Said: "Smallest astronomical body known to be in hydrostatic equilibrium. Famous for"
- Now: "Smallest and innermost of Saturn's major moons, not quite big enough to be round. Famous
  for"

**28. Proteus.** NASA/JPL, "Planetary Satellite Physical Parameters" (10 December 2026),
https://ssd.jpl.nasa.gov/sats/phys_par/: mean radius 208 km, give or take 8, against 198.2 km for Mimas.
NASA (no date), https://science.nasa.gov/neptune/moons/proteus/: "an odd box-like shape".

- Said: "Nearly as large as Mimas but irregularly shaped, the largest irregularly shaped body in the
  solar system."
- Now: "Slightly larger than Mimas, with an odd, box-like shape instead of a round one."

**29. Adrastea.** NASA (no date), https://science.nasa.gov/jupiter/jupiter-moons/adrastea/, on Jupiter's
inner moons: "Adrastea is the smallest within this group". The claim about the whole solar system had no source.

- Said: "One of the smallest moons in the solar system."
- Now: "The smallest of Jupiter's four small inner moons."

**30. Comet Encke. Two official sources disagree.** NASA (no date),
https://science.nasa.gov/solar-system/comets/2p-encke/, gives it "the shortest orbital period of any
known comet". NASA/JPL's Small-Body Database (read 2026-12-22), https://ssd-api.jpl.nasa.gov/sbdb.api,
lists 311P/PANSTARRS at 1,180 days, about 3.23 years, against 3.30 years for Encke. The line now
claims neither.

- Said: "The shortest-period named comet, source of the Taurid meteor showers."
- Now: "A comet with one of the shortest orbits known, once round the Sun every 3.3 years. Source of
  the Taurid meteor showers."

**31. Makemake.** NASA (no date), https://science.nasa.gov/dwarf-planets/makemake/: "the second-brightest
object in the Kuiper Belt as seen from Earth". Brightness, not size.

- Said: "Second-largest known Kuiper Belt object after Pluto."
- Now: "Second-brightest Kuiper Belt object seen from Earth, after Pluto."

### F. Maps, the home and the keys

**32. What is parked at the Sun-Earth L2 point** (`data/maps/lagrange_pairs.ron`). ESA (27 March 2025),
https://www.esa.int/articles/about-us/directorates/operations/farewell-gaia-spacecraft-operations-come-to-an-end:
Gaia was moved "away from L2 and into a stable retirement orbit". ESA (23 October 2013),
https://sci.esa.int/web/planck/-/53116-last-command-sent-to-esa-planck-space-telescope: Planck was
"nudged away from its operational orbit". Webb (https://science.nasa.gov/mission/webb/orbit/) and Euclid
(https://www.esa.int/missions/about-us/directorates/science/euclid) are there.

- Said: "JWST + Gaia + Euclid + Planck"
- Now: "JWST + Euclid"

**33. Metal from raw ore** (`data/self_sufficiency/cannot_close.ron`). It compared a power (75 kW) with a
day's energy. `data/home_outline.json` plans 4.0 kWh a day for this home; 75 kWh is 18.75 of those days.

- Said: "draws 75 kW, about 18 times this whole home's daily power budget"
- Now: "draws 75 kW, so one hour of digging uses more electricity than this whole home uses in 18
  days"

**34. The key that shows labels** (`data/keymaps.ron`). Settings, Controls calls the same key "Reveal
labels". One thing, one name.

- Said: "Peek through walls (hold)"
- Now: "Reveal labels (hold)"

### G. Garden plants (`data/plants.csv`)

**35. Garlic.** University of Minnesota Extension (reviewed 2026),
https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/growing-garlic:
"harvest garlic between late June and late July".

- Said: "planted from cloves in fall for spring harvest"
- Now: "planted from cloves in fall for harvest the next summer"

**36. Kale.** University of Minnesota Extension (no date),
https://extension.umn.edu/garden-and-home/yard-and-garden/gardening-in-minnesota/growing-collards-and-kale:
"do best in loamy, well-drained soil with high organic matter".

- Said: "Hardy leafy brassica tolerating frost and poor soil - unprotected"
- Now: "Hardy leafy brassica that stands frost and does best in well-drained soil rich in organic
  matter - unprotected"

**37. Fig.** UC Master Gardeners of San Luis Obispo County (no date),
https://ucanr.edu/site/uc-master-gardeners-san-luis-obispo-county/figs: "Some fig trees can produce two
crops a year."

- Said: "Ancient deciduous tree fruiting twice per season"
- Now: "Ancient deciduous tree - some kinds can bear two crops a year"

**38. Tea.** FAO (no date), https://www.fao.org/markets-and-trade/commodities-overview/beverages/tea/en:
"Tea is the world's most consumed drink, after water."

- Said: "the world's most consumed beverage"
- Now: "the world's most consumed drink after water"

**39. Rapeseed and canola.** 7 CFR 810.301, https://www.law.cornell.edu/cfr/text/7/810.301: canola's oil
has "less than 2 percent erucic acid in its fatty acid profile". Not all rapeseed is canola.

- Said: "Cool-season brassica oilseed sold as canola - seedlings"
- Now: "Cool-season brassica oilseed - the kinds low in erucic acid are sold as canola - seedlings"

**40. Fennel.** Ask Extension, answer 895018 (20 March 2025),
https://ask.extension.org/kb/faq.php?id=895018: there "doesn't appear to be enough research on fennel to
say" whether it holds back other plants.

- Said: "its roots leak anethole which stunts germination and growth of most neighbours so give it a
  bed of its own"
- Now: "often said to hold back its neighbours though there is little research to show it - many
  gardeners give it a bed of its own"

**41. Arugula.** NDSU Extension (no date),
https://www.ndsu.edu/agriculture/extension/publications/garden-table-leafy-greens: "a quick crop, with 35
days to maturity". Quick, but this table's own spinach is ready sooner (40 days against 45).

- Said: "Sharp peppery salad brassica ready sooner than any other green - warm"
- Now: "Sharp peppery salad brassica and one of the quicker greens - warm"

**42. Chicory.** Purdue University, from James A. Duke's *Handbook of Energy Crops* (1983),
https://hort.purdue.edu/newcrop/duke_energy/Cichorium_intybus.html: "cultivated for roots used as a coffee
substitute". That is a different kind from the red heads this plant is.

- Said: "when it matures in cool weather and the root roasts as a coffee substitute"
- Now: "when it matures in cool weather - other kinds are grown for the root which is roasted as a
  coffee substitute"

### H. The quests

**43. Licences and ways back in** (`data/onboarding/quests.json`). [`LICENSING.md`](../../../LICENSING.md):
code AGPL-3.0-or-later, docs and Library CC BY-SA 4.0, plain data CC0 1.0. The ways back in are those of
finding 12.

- Said: "This is the only way to recover your identity if you lose your device. Store it"
- Now: "It is your main way back in if you lose your device (trusted people you choose, or an
  encrypted backup file, can help too). Store it"
- Said: "This is a public-domain project. Everything built here belongs to everyone."
- Now: "HumanityOS is free and open source: the code is under the AGPL, the docs and Library under
  CC BY-SA, and our own plain data under CC0 (public domain)."

**44. A Library title** (`data/quests/survival.ron`). `data/library/catalog.json` lists the document as
"Handwashing and Hygiene".

- Said: "Read: Handwashing and Personal Hygiene (Library)"
- Now: "Read: Handwashing and Hygiene (Library)"

### I. Kitsap's stream buffers (`data/laws/laws.json`, added the same day)

**45. How far to stay back from a stream.** Kitsap County Code (KCC) 19.300.315, Table 19.300.315, read in
the signed ordinance that last rewrote it: Kitsap County Ordinance 633-2024 (adopted 14 October 2024),
pages 89 to 93 of its appendix, a scan the county hosts,
https://www.kitsap.gov/dcd/PEP%20Documents/Kitsap%20County%20CAO%20Ordinance%20and%20Amendments.pdf:
"This Ordinance shall take effect on April 1, 2025." The scan shows the old figures struck through:

| Water type | Buffer since April 1, 2025 | Before | Narrower urban growth area width | Building setback |
|---|---|---|---|---|
| Type S (shorelines of the state) | Title 22, the Shoreline Master Program | the same | none | Title 22 |
| Type F (fish habitat) | 200 ft | 150 ft | 150 ft | 15 ft beyond the buffer |
| Type Np (no fish habitat, flows all year) | 100 ft | 50 ft | 75 ft | 15 ft beyond the buffer |
| Type Ns (no fish habitat, seasonal) | 100 ft | 50 ft | 75 ft | 15 ft beyond the buffer |
| Type O (streams that sink into the ground, joined to no other water) | 50 ft | not listed | 50 ft | 15 ft beyond the buffer |
| Lakes under 20 acres | 100 ft | the same | none given | 15 ft beyond the buffer |

The county's own form, "UGA Alternative Buffer Width Certification" (revised 19 March 2025),
https://kitsap.gov/dcd/FormsandBrochures/UGA%20Alt.%20Buffer%20Width%20Cert.pdf, gives the same figures
(but calls the narrower Type O width "Not Applicable"), and limits the narrower widths to new or redeveloped apartments, redeveloped commercial or institutional
sites, and ecosystem restoration, each with a habitat management plan. KCC 19.300.315(A)(5) lets the
county cut a buffer by up to 25% in its simplest decision (Type I), by 25 to 50% for a single-family home
after public notice (Type II), and by more only through a variance (Type III). What the stream types mean:
WAC 222-16-030 (Washington State Legislature),
https://app.leg.wa.gov/WAC/default.aspx?cite=222-16-030.

- Said: "(for example, larger fish-bearing 'Type F' streams generally get a 150-foot buffer plus a
  15-foot building setback). Buffers can sometimes be reduced (often up to about 25%) only with an
  approved request."
- Now: "Since April 1, 2025, streams with fish habitat ('Type F') get 200 feet, and streams without it
  ('Type Np', which flow all year, and 'Type Ns', which are seasonal) get 100 feet; buildings stay
  another 15 feet back. The largest streams, bigger lakes and the saltwater shore ('Type S') follow the
  county's Shoreline Master Program instead, and a few kinds of project in urban growth areas may use
  narrower buffers. A buffer can be reduced only with the county's approval, by up to 25% in the simplest
  kind of request."

## Checked and left alone

- **Food groups** (`data/food_system.ron`): the nuts line ("Among the most energy-dense plant foods there
  are, though pure oil holds more") and the water line ("with none at all most people would die in three
  to seven days") were already corrected on this branch's starting point.
- **"Garden > Variety Greens and Beans > Plant"** (`data/quests/getting_started.ron`) and **"(I,
  Compost)"** (`data/quests/survival.ron`): the buttons read "Plant this tower" and "Compost and draw off
  urine". A step may take 64 characters on the screen, its count included, and a test holds that. The
  full button names make 74 and 73.
- **"Water: wave mesh detail slider"** (`data/lod/categories.ron`): true that it repeats its label, but
  Settings skips that row, so nobody sees it.
- **Borderline seasons**: Carina, Vela, Cancer, Capricornus, Libra, Lynx and Pyxis sit close enough to a
  season's edge that either word is fair.
- **In the wallet guide**: identity checks at exchanges "required by law", deposits in "a few seconds to a
  minute" (Kraken, 10 December 2026,
  https://support.kraken.com/articles/203325283-cryptocurrency-deposit-processing-times, calls Solana
  "near-instant"), the rules for the recovery phrase.

## Still unknown

- **Whether Kitsap has changed the stream buffer table again since April 2025.** Its online code refuses
  this reader (below); opening KCC 19.300.315 there in a browser would settle it.
- **Bank withdrawal "$0-25" and "1-5 business days"** in the guide were not checked. Each exchange's own
  fee page would settle it.
- **Whether Achernar is still the flattest star known.** A recent table of measured star shapes would say.
- **How strongly fennel holds back other plants in a garden**, as opposed to its extracts in a dish.
- **What the Chinese page should say beyond "check the law where you live".** The notice in finding 7 says
  its rules reach services offered into mainland China. A lawyer there would settle what an open-source
  guide may show.
- **"Future lunar gateway candidate"** at three Earth-Moon points of the map: noticed, not checked.

## Sources that could not be reached

- https://www.codepublishing.com/WA/KitsapCounty/ and https://ecode360.com/49527747, Kitsap County's code
  online (both 403); the signed ordinance on the county's own site was read instead.
- https://solana.com/docs/core/fees (answers 429 to this reader); the same text was read at the
  Foundation's public source on GitHub.
- https://constitution.congress.gov/constitution/amendment-26/ (403); the National Archives' transcript
  was used.
- https://www.coinbase.com/legal/trading_rules and Coinbase's fee help pages (403), and
  https://www.gemini.com/fees/web-fee-schedule (needs a browser). Only Kraken's fees were read.
- https://www.moonpay.com/legal/pricing-disclosure-usa (404).
- https://www.iau.org/public/themes/constellations/ (404).
- https://extension.usu.edu (certificate error); pubmed and link.springer.com (browser checks), for
  fennel.

## What it means for this project

**Certain:**

- The Chinese translations of every changed line are now out of date and need doing again.
- When BUG-636 is fixed, the "Not working yet" note in section 2 of the guide and the sentence pointing to
  it in section 5 come out.
- Two map entries are filed at the wrong point, which is data and was not changed here. The Minor Planet
  Center lists Eureka at Mars' L5, not L4
  (https://minorplanetcenter.net/iau/lists/MarsTrojans.html, 30 May 2026) and Hektor at Jupiter's L4, not
  L5 (https://minorplanetcenter.net/iau/lists/JupiterTrojans.html).
- `data/glossary.json` (`usdc`, `gas_fee`) repeats two of the claims corrected here, and the guide shows it
  as its section 9.
- `data/external/catalog.json` still links to benefits.gov, which works only as long as the redirect does.

**Judgement call:**

- Naming no country in the guide. It keeps the guide true everywhere and neutral, but tells a reader in
  mainland China less than the notice does. That is the operator's to decide.
- Saying fennel's evidence is thin rather than dropping the advice: gardeners do keep it apart, and doing
  so costs nothing.

**Again: not legal advice, not investment advice.** Before relying on a law or a price here, open the
source and check its date.
