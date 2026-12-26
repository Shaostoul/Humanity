# Solana Wallet Integration

Solana keys are Ed25519. The wallet's key is made from the same 32 bytes the recovery phrase writes down (the identity's seed), under its own label, so the wallet needs no separate app and no extra setup, and the wallet key is never the identity's root.

> **Changed 2026-11-19** (the PQC review's item 2, docs/reference/research/2026-11-16-pqc-review/; decided by the operator on 2026-11-16). Until then the identity key WAS the wallet: the seed itself was the Ed25519 private key, so exporting the wallet key to any wallet tool handed over the whole identity and every past private message. Every wallet address changed with the fix, with no migration and no notice in the apps, since nobody uses the app yet (operator, 2026-11-20). The canonical row: docs/reference/cryptography.md, "Solana wallet".

**Checked against the code 2026-12-22** (BUG-636). What each app has today:

| | Website (`web/pages/wallet-app.js` on `web/shared/wallet.js`) | Desktop (`src/gui/pages/wallet.rs`) |
|---|---|---|
| View | Address, QR, SOL and USDC balances, the 10 newest transactions with what each moved | Derived address and QR. No balance is fetched: nothing outside the snapshot test sets `wallet_balance` |
| Send | SOL, USDC and NFTs, on a server whose owner turned payments on (below) | None: the send card says the desktop cannot send yet and names the website's Wallet page on this app's server (BUG-541, GitHub issue 24, held by `src/gui/pages/wallet_tests.rs`) |
| Trade | Not offered, because of Jupiter's terms: [the finding](../reference/findings/2026-12-22-jupiter-trades.md). The Swap tab says so | None |
| Stake | Shows the stakes and the validators. Staking and unstaking are **not built**, and the page says so (BUG-619) | None |
| NFTs | Their names (Metaplex), not their pictures, which are on other sites | None |
| Check a coin | Any coin's facts, with or without a wallet ("Checking a coin", below) | The same, without unlocking the wallet (`src/gui/pages/coin_check.rs`) |

The desktop page is behind the website in all of them but the last, against the rule that native leads (CLAUDE.md,
"Web MIRRORS native"). It can use the same two doors below.

## Key Derivation

```
Identity seed (the recovery phrase's 32 bytes of entropy)
  -> BLAKE3 derive_key("hum/ed25519-wallet/v1", seed) = the wallet's 32-byte Ed25519 private key
     (native src/net/identity.rs wallet_secret_from_seed, web web/shared/wallet.js walletSecretFromSeed)
  -> Concatenate: [32-byte private key + 32-byte public key] = Solana Keypair (64 bytes)
     (web exportSolanaKeypair)

Ed25519 Public Key (32 bytes)
  -> Base58 encode -> Solana Address (e.g., "7xK9m...")
```

- Public key -> base58-encode -> Solana address
- Private key -> sign Solana transactions
- BIP39 24-word recovery phrase backs up both identity AND wallet
- The wallet key is re-derived from the seed when needed and never stored; the seed itself is protected by the same PBKDF2-600k vault

## Asking Solana: through this page's own server

Solana's public servers answer 403 "Access forbidden" to any request that says which website it comes
from, which every browser's does (measured 2026-12-22). So the page asks its own server, and the server asks
Solana (`src/relay/api_v2_solana.rs`). Neither door passes on whatever a page sends: each takes one of a
few named questions. Anybody can ask those, so what they can cost is bounded: 60 a minute from one network
address, 8 KB a question, the first 128 bytes of an account (16 KB when a coin is checked), and eight reads with each
network's servers at a time for everyone together: 2 histories, 2 checks of a coin and 4 of the rest. The others wait their turn, and none holds a place for more
than 12 seconds.

**What became of payments is asked for everybody in one question**, every 3 seconds at the most (`Looks`).
Measured on 2026-12-22: Solana's public servers let one address ask this about five times in ten seconds, and count
the refused ones too, while all of a server's people share its address. With a question for each, one stranger or
three people paying at once would use that up, and a person who paid would not hear that it went through. One
question takes up to 256 payments and is answered in under 0.2 seconds, from Solana's memory of the last minute
(it held payments 290 slots old and none 300 old; 250 is what is trusted). That holds every payment that can still
go through. Only for one from before that, on a page opened again later, are Solana's records asked: four payments a
question, every 9 seconds, because each one they do not have takes one to two seconds. Strangers asking about made-up
payments can crowd *that* question. Then, or when a server cannot look so far back at all, the page is told *over*:
it is over, how it ended is not known now. The page asks again, and lets go of the payment only at the fifth such
answer or later, two minutes or more after the first (*long_ago*, below). One is never enough: the next look may say
that it went through, and a phone that slept used up the time without looking. They are counted with the payment the
browser keeps, so a phone that locks after half a minute gets there on a later visit.

Everything else a page asks still counts against what Solana's public servers allow one address: a few strangers can
make balances and histories say that Solana did not answer. A busy server needs a Solana server of its own
(`SOLANA_RPC_URL`).

| Door | Feature switch | Takes |
|---|---|---|
| `POST /api/v2/solana/read` | `wallet`, on | `balance`, `tokens`, `history`, `accounts`, `follow`, `stakes`, `validators`, `coin` |
| `POST /api/v2/solana/pay` | `wallet_payments`, **off** until the owner says yes | `start`, `try`, `send` |

- The body is `{"network": "mainnet" | "devnet" | "testnet", "ask": ...}`; Settings, Wallet picks the network,
  and the page says so while it is a practice one. A server's owner may name another Solana server for
  mainnet (`SOLANA_RPC_URL`).
- **The history** asks about two addresses: the wallet's, and where it keeps its USDC. USDC paid into an account
  that is already there is listed under that account alone. Both lists are asked for at once, and what each
  transaction moved in one question after them. Solana's public servers take 2 to 6 seconds for each, so the
  amounts are waited for until 10 of the 12 seconds are gone; then the rows go out without them, marked not
  `read`, and the page offers to ask again (BUG-672). A history is the eight newest transactions, because those
  servers tell the contents of about nine in ten seconds to one address and refuse the rest (BUG-674). So a second
  person's history within ten seconds of the first still comes without its amounts, on a server whose owner has
  named no Solana server of their own.
- The server cuts Solana's answers down to what the page shows: the validators are 314 KB as Solana
  sends them, eight transactions about 240 KB.
- **Why payments are off at first:** in some places passing payments on for other people may need a licence:
  [the finding](../reference/findings/2026-12-22-passing-on-payments.md). `/api/server-info` says whether this
  server does, and the Send tab gives the reason instead of the form where it does not.
- **What a payment may be:** SOL, or a token (opening the other person's account for it if need be), one
  signer, in Solana's older transaction form. The server reads each one and refuses anything else.
- What the server learns: the address asked about, and from which network address, as any website learns
  what is asked of it. It keeps no record of either.

## Checking a coin

Built 2026-12-22 (step 4 of [money-page.md](money-page.md)). In the Wallet, "Check a coin": paste any coin's
address and read, in plain words, what the Solana blockchain says about who can change it. It needs no wallet,
no sign-up and no unlocking, and shows nothing of the reader's.

```
the app or the website -- {"coin": {"address": ...}} --> its server (src/relay/coin_check.rs) --> Solana
       ^                                                       |
       '-- a report: sentences by key, and what fills them <---'  read by crates/humanity-protocol/src/coin_facts/
```

**All reading happens on the server**, in one place for both apps: a report is a list of questions, each with
its answer, a list if there is one, and what the answer means and does not rule out. Every sentence is a key
under `coin_facts.` in `data/i18n/en.json` with the values for its gaps, so each app shows it in the reader's
own language. An app older than its server says so in place of a sentence it does not have.

| Question | Read from |
|---|---|
| What does it call itself? | the coin's own account (Token-2022's metadata) and Metaplex's |
| Can someone make more of it? Can someone freeze your coins? | the coin's own account |
| Can its name or picture be changed? | who may change the name, and who may point the coin at another |
| Does it have special rules built in? | Token-2022's list: taking coins, a fee on every transfer, a program that can refuse one, stopping them all, new accounts that start frozen, coins that cannot be sent, hidden amounts, amounts shown larger or smaller than held, burning that needs somebody's yes, deleting the coin |
| Who gets the creator fee, and can that change? | the launch site's own records: the sale, the pool, the fee record and each receiver |
| How many are there? | the coin's own account |
| Which accounts hold the most? | Solana's list of the 20 largest accounts, and whose each is |
| What is it trading for? (2026-12-23) | the coins and the SOL in the pool it trades in, or in its launch site's first sale; for the dollars, a large pool of SOL against USDC |

**It opens on an example (2026-12-23).** The operator: "Can we default with HOS selected and displaying the ticker?
Anyone can switch to any other CA but, just to showcase how it works", and "I figure we default to me and explaining
what people are looking at. Then they can click to search a new CA and the data for the CA comes up." So the box holds
the example's address, its answers are asked for when the tab is opened (never when the Wallet is), and two lines say
that it is an example and what the answers are. "Check another coin" empties the box and puts the cursor in it; one press
on the box selects the whole address, so a paste replaces it. What a person typed is never replaced. The example is a row
of `data/coins/known_programs.json` (`example`), so a server's owner can name another coin, or none: then the box is empty
and nothing is asked. It is a coin that the maker of this app earns from, and being shown first is an advantage no other
coin has, so the line above the box says both, and the coin's full notice stands over the first answer. That line has two
texts: the one that speaks of an example is used only while the example is that coin. If the reading fails, that is
said under the example's address, and nothing older is shown in its place.

**The coin's short name stands over its address**, with a "$" before it as people write one ("$HOS"). One short word stands
as it is. Anything else is put in quotation marks, so that a hostile name cannot read as this page's words. A coin without
a short name shows none.

**The price (2026-12-23).** It had none at first. The operator: "Why not show the current price of the coin?" No source
forbids it ([the price-card finding](../reference/findings/2026-12-19-hos-price-card.md)); leaving it out had been a
judgement. A price alone misleads, because anybody can set one with a little money. So the row, the same for every coin,
always says beside it:

- **How much money is really there.** The SOL in the pool, less the fees that wait there to be collected. PumpSwap works
  out some prices as if there were more SOL than there is ("virtual quote reserves"): that is in the price, is said in a
  line of its own, and is not counted as money. A place with less than 1 SOL (`price.least_sol`) has no price worth telling.
- **What that means**: every sale pushes the price down, a few trades can push it up, and it can fall to nothing.
- **When it was read, which pool, and the pool's address** with a button that copies it, because anybody can look it up. Of
  several pools the one with the most money is told, and that it is one of several.
- **Dollars** come from a large pool of SOL against USDC, a row of the same file (`price.dollars`): two more accounts in the
  same question, no other service. If it does not answer, holds too little or makes no sense, SOL stands alone and the
  page says so. The website's own SOL price could not serve: each reader's browser asks CoinGecko for it.
- **Not shown**: a change over a day, a market value, what somebody's coins are worth, a colour for up or down, a chart (see
  [the finding on where one could come from](../reference/findings/2026-12-23-a-price-chart-for-any-coin.md)).

Only Pump.fun's first sale and PumpSwap's pools against SOL can be read. Anything else is "Not known here", never zero and
never a guess, and so are empty or impossible numbers, a pool whose accounts are not its own, and a coin whose amounts are
shown other than held. Other pools of a coin are found among its largest accounts, so only a server that has that list
sees them.

**What is shown is read again about once a minute** while somebody can see it, and not while the page is hidden, another
tab is open or the window is put away. The operator: "if it's a live verifiable feed of it? Then aren't we ok?" The time
stands beside the price. The website changes only the lines that differ, so what somebody selected stays selected. When a
reading fails, a line over the answers says so and from when they are.

**What it must never do** ([the plan](money-page.md), "The coin checker", and
[the finding of 2026-12-22](../reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md)):

- **No verdict.** No score, no colour for good or bad or for up or down, no link to buy or sell. The words "safe",
  "risky", "scam" and "verified" are not used. The same address gives everybody the same answer.
- **Never a clean answer over a gap.** What Solana did not answer is "Not known" or "Partly known" beside its
  question. A rule not known here is named by its number on Solana's list, and so is one whose contents are not
  as they should be. A list of rules that breaks off says that there may be more. An account counts only when the
  right program owns it, because anybody can fill an account of their own with anything.
- **No coin is special in the code.** Who here earns from a coin is a row of data (`disclosures` in
  `data/coins/known_programs.json`, naming a sentence): its notice is shown above the answers, which are worked
  out as for any other coin. The line above the box, which says that the maker of this app earns from one coin,
  stands there whatever is checked.
- **A coin's name is a stranger's words.** It is shown on one line, in quotation marks it cannot close, at most
  40 characters, without letters nobody can see, and always as text.
- When it was read and what such a reading cannot tell stand under every report, with a button to report a wrong
  answer (the Bugs page).

**Launch sites and trading pools are rows** of `data/coins/known_programs.json` (the server's own file first, or
the copy built in): a site's name, its programs, and which known layout its records have; a pool's name, and the
program that owns it or the one account that holds its coins. One layout exists, Pump.fun's. A second site with
other records needs a layout in `coin_facts/accounts.rs`. That layout was read from Pump.fun's public documents
(github.com/pump-fun/pump-public-docs, which has no licence, so nothing of it is copied) and checked against live
accounts. Pump.fun's website is never asked: its terms forbid it. Two things its documents say shape the words: an
instruction lets Pump.fun redirect a fee whose record its maker has given up, and a fee can be turned over to
everybody who holds the coin.

**The largest accounts need a Solana server of the owner's own** (`SOLANA_RPC_URL`). Measured on 2026-12-22:
Solana's free public servers refuse that question to everybody. Without one the page says "Not available on this
server" and shows what the coin's own sale and first pool hold, which are read by their addresses. They are
always called accounts, never people: one person can have many.

**What a check costs:** two questions (the coin with its name, sale, fee record, first pool and the pool dollars come from;
then what those point at). On a server with a Solana server of its own, one for the largest accounts, and up to two for
whose they are and what other pools among them hold. A whole report is kept for a
minute, so a coin many people look up at once is asked about once; one with a gap is not kept, and with the Dev
page's "turn off all reuse" nothing is. A check stops waiting after 10 of its 12 seconds and says what it has.
The `wallet` feature switch covers it: a server that has it off offers no checker, and the page says so.

**Held by** `crates/humanity-protocol/src/coin_facts/tests.rs` (five real coins as Solana answered on 2026-12-22 and 23,
an invented coin for each dangerous rule, and thousands of broken accounts), `src/relay/coin_check_tests.rs` (the
door, with a stand-in for Solana), `src/gui/pages/coin_check_tests.rs` and
`scripts/tests/coin-check-web.test.js` (both apps drawing the same kept report). No test asks the network.

## Making a payment

First it is **looked over**. The page asks who the address belongs to: a coin's own address, or an account that
holds tokens, belongs to a program, and money sent there would be lost, so it is refused. The amount is read as
a whole number of the coin's smallest part (a billionth of a SOL) and shown back from that number, so the box
shows exactly what will be signed. The box names the network, the whole addresses it leaves and goes to, the amount
and any account it opens; for an NFT, the NFT's own address too, since anybody can copy a name. Marks that cannot
be seen are taken out of the name: one that turns the reading direction would show the address after it backwards.
**What the box shows is what is signed.** `send()` takes that one record and asks the server about none of it
again, whatever the form, the server or another tab says by then. If another tab has signed somebody else in, the
wallet that would sign is not the one shown, and nothing is sent. Payments are made one at a time: until one has one of the
first four ends below, nothing else is looked over or sent, in any tab.

Then `pay()` in `web/shared/wallet.js`, for every kind:

1. **Start**: a recent blockhash, which makes the payment valid for 150 blocks (about half a minute on
   2026-12-22), the slot it is from, and the last block it is valid in.
2. **Build** the message: its accounts, the ones that change first, and its steps.
3. **Try** it on Solana with 64 empty bytes where the signature goes. A payment that cannot work (too little
   SOL) stops here, with Solana's own reason, unsigned and unsent.
4. **Sign** on this device, and **send**.
5. **Follow** it by its own signature, every 3 seconds, until it is one of:
   - *confirmed*: it went through.
   - *failed*: Solana took it and then refused it. Only the fee is gone.
   - *expired*: it can never go through, so paying again is safe. This is said only when it is certain: a block
     after the payment's last one must be final, and the server that has not seen the payment must itself have got
     that far and look back to when it was made. Solana's address has many servers behind it, so all of it is
     looked up on the one that answers. What is final is asked first, and is the same on all of them.
   - *long_ago*: it is over, but from before that server's own records begin (a little over 4 hours back on mainnet
     on 2026-12-22), or those records could not be asked, five times over. Behind the records is a store a server
     may fail to reach, and "not seen" from it would not be certain. So whether it went through cannot be told, and
     the page says to look it up on Solscan before paying again.
   - *unknown*: nobody could say within two and a half minutes. Paying again now could pay twice.

When the answer to **send** is lost, or is a no that Solana may give after passing a payment on, the payment may
be on its way, so it is followed rather than called failed. An answer cut off on its way, or a word the page does
not know, is no end either. The page says "nothing was sent" only when that is certain. Before it is sent, the
browser keeps its signature (`hos_wallet_unfinished_<network>`) until it has one of the first four ends, and so does the open page: a page closed or reloaded meanwhile looks for it when it is opened again. One for each network, so that a practice
payment nobody can account for holds up no real one. A browser with no room to keep it sends nothing, and says so, since a payment
out of sight could be paid twice.

**Addresses.** A token lives at an address worked out from the owner's: a hash that must not be a point on
Ed25519's curve, tried from 255 down until one is not (about half the first tries are). `isOnCurve` checks it.
The same check refuses to send to an address nobody can hold the key to. The confirm box shows the whole
address, because one made to look like another shares its first and last letters.

**Held by** `scripts/tests/wallet-payments-web.test.js` (every payment is read back by a second reader of
Solana's format, and its signature checked by Node), `scripts/tests/wallet-page-web.test.js` (the page's own
buttons, pressed) and `src/relay/api_v2_solana_tests.rs`, which takes the
same payments from `scripts/tests/fixtures/wallet-payments.json`. On 2026-12-22 Solana's mainnet also dry-ran
all three kinds built by this code (`simulateTransaction`, unsigned, nothing sent) and accepted each. No real
payment has been made with it yet.

### Before an owner turns payments on

Nobody has made a real payment with this. First:

1. Make one small real payment of each kind, in a browser on a computer and on a phone: SOL, USDC to someone who
   has a USDC account, USDC to someone who has none, an NFT.
2. With a Solana server of your own (`SOLANA_RPC_URL`): ask it, with `getSignatureStatuses` and
   `searchTransactionHistory`, about a payment you know went through, some hours old but newer than its
   `minimumLedgerSlot`. It must find it. A server that keeps no history and answers "not seen" instead of an error
   would have this code say *expired*, "you can send it again", of a payment that went through.
3. Read `docs/reference/findings/2026-12-22-passing-on-payments.md`.

### What can still go wrong

Known on 2026-12-22 and left as it is.

- **The same recovery phrase on two devices.** A payment whose end is not known yet is known only to the browser that
  made it. The same account on another device or in another browser, or restored after clearing the site's data, can
  pay again. The page says so when it cannot tell how a payment ended (`wallet.tx_unknown`).
- **A payment let go that did go through.** At the fifth *over* or a later one, the page stops waiting even if the
  next look would have said *confirmed*. A device clock that jumps ahead cuts the two minutes short, never the five
  looks. The page then says that it cannot tell, and to look on Solscan before paying again.
- **A server of Solana's on a dead branch** of the chain, cut off before the payment, could have it called *expired*.
- **The person's own HumanityOS server is trusted**: it serves the page itself, so a dishonest one could say or show anything.
- **Slow, with nothing lost.** Strangers can crowd the question about older payments, and use up what Solana's public
  servers allow this server for balances, histories and new payments. Four or more people behind one address (a home,
  a school), all waiting for a payment at once, reach this server's own limit for an address, and wait longer.

## What was planned, and is not built

- **Staking**: Solana's stake program (pick a validator, stake, unstake, see the rewards).
- **Trading**: only with a service whose terms fit free software, after a new finding.
- **NFTs of our own**: game items, skill certificates, deeds. In-game things need no blockchain today.
- **Double confirmation** for large amounts.

## Base58 Encoding (no library needed)

```javascript
// Base58 alphabet (Bitcoin/Solana standard)
const ALPHABET = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';

function base58Encode(bytes) {
  // Convert byte array to BigInt, then repeatedly mod 58
  // ~30 lines of code, no dependencies
}

function base58Decode(str) {
  // Reverse of above
}
```

## Security

### Key Protection

- Private key never leaves the device
- Transaction signing happens client-side only; the server is handed a payment already signed, which it cannot change
- No private key sent over network (ever)
- The wallet key is derived from the seed under its own label, one way: exporting it exposes the wallet and nothing else (since 2026-11-19; before, it WAS the identity's seed)
- The recovery phrase restores wallet access (same 24 words)

### Transaction Safety

- Confirmation modal for all outgoing transactions
- The whole address of the other person, the amount, the fee, and the worth in US dollars (CoinGecko)
- Every payment is tried on Solana before it is signed (above)

### Warnings (displayed prominently)

```
HumanityOS is in active development (pre-v1.0).
Your wallet keys are stored locally on your device.
We cannot recover lost keys or reverse transactions.
Back up your 24-word recovery phrase -- it protects both your identity AND your wallet.
Use at your own risk.
```

## UI Integration

### Settings Page

```
-- Wallet ----------------------------------
  Solana Address    7xK9m...abc123  [Copy]
  Network           [Mainnet]
  Show balance      [  ON  ]
--------------------------------------------
```

## Files

| File | What |
|------|--------|
| `web/shared/wallet.js` | The wallet's key, its addresses, every question and payment |
| `web/pages/wallet-app.js`, `wallet.html` | The page |
| `src/relay/api_v2_solana.rs` | The two doors, and what a payment may be |
| `src/relay/coin_check.rs` | Checking a coin: what is asked of Solana, and for how long an answer is kept |
| `crates/humanity-protocol/src/coin_facts.rs`, `coin_facts/` | What a coin's accounts say, as sentences by key |
| `data/coins/known_programs.json` | The launch sites and trading pools known by name |
| `src/gui/pages/coin_check.rs`, `src/gui/widgets/coin_facts.rs` | The desktop's checker, and the drawing of a report for any page |
| `web/shared/coin-facts.js`, `coin-facts.css` | The website's, for any page |
| `src/relay/features.rs` | The two switches |
| `web/pages/settings-app.js` | Settings, Wallet: the address and the network |
| `web/chat/chat-profile.js` | No wallet on another person's profile card: an address cannot be worked out from a public identity key (removed 2026-11-19) |

No npm packages and no build step: the Web Crypto API, about 30 lines of base58, and SOL's price from
CoinGecko's public API.

## Relationship to Existing Systems

- **Identity**, the wallet is NOT the identity: its Ed25519 key is derived from the identity's seed under its own label (`hum/ed25519-wallet/v1`, since 2026-11-19), while the identity is Dilithium3 / ML-DSA-65. Same recovery phrase, same recovery.
- **Donations**, Donation page shows the server owner's derived Solana address automatically.
- **Marketplace**, Future: listings can accept SOL/USDC payment directly via wallet.
- **Game**: none. There is no money in the game, so no in-game currency (operator, 2026-12-24: [ship-stores.md](ship-stores.md)).
- **NFTs**, Future: game items, achievements, certifications as on-chain assets.

## Legal Disclaimer

The wallet is a self-custody tool: people hold their own keys, and HumanityOS never has their money. Whether a
server that passes payments on needs a licence is a question for each owner
([finding of 2026-12-22](../reference/findings/2026-12-22-passing-on-payments.md)).

Standard self-custody disclaimer (displayed on first wallet use + in settings):

"HumanityOS provides self-custody wallet tools. You are solely responsible for your private keys and recovery phrase. We cannot access, recover, or reverse any transactions. Lost keys mean permanently lost funds. This software is provided as-is with no warranty. Use at your own risk."
