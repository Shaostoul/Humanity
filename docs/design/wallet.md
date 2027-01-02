# The crypto wallet: removed on 2027-01-01

HumanityOS had a Solana wallet from 2026 until 2027-01-01. It is gone from the app, the website and the server, with no
switch left behind.

> The operator, 2027-01-01: "Let's remove the wallet then. We don't have to handle it for now. It's an extra layer with
> incredible complexity and risk. We can just leave this for later like a DLC? If we even actually want to add it?"

**Why.** It was the only part of HumanityOS that could lose somebody's money. Nobody used it: the operator never sent a
coin to one, and no payment with real money was ever made through it. The app stores have rules of their own for a
currency wallet ([the finding](../reference/findings/2027-01-01-app-and-game-stores.md)), and whether a server that
passes payments on needs a licence depends on the country ([the finding](../reference/findings/2026-12-22-passing-on-payments.md)).

**What left:** the Wallet page and its guide, Settings > Wallet, sending, balances, history, NFTs, stakes, the key
(`hum/ed25519-wallet/v1`), and the server's `/api/v2/solana/read`, `/api/v2/solana/pay` and `wallet_payments`.

**What stayed:** the 24 words and everything made from them, unchanged; the addresses on the Donate page, which are text to
copy; the books of the Money page; and "Check a coin", which reads public facts and never needed a wallet
([coin-check.md](coin-check.md)).

**The last commit that holds it:** `2f8b53f393` (main, 2027-01-01). The release v0.1601.0 holds it too.

## If coins are in one

The 24 words still open it: the wallet's key is worked out from them, and no other wallet app knows how. The old version
has no button that sends coins (the desktop never could, and united-humanity.us never turned payments on), so a small
script gives the key in the form other Solana wallets take. **Nobody from HumanityOS ever asks for your 24 words, and no
website needs them for this.** In a copy of this repository:

```
node scripts/wallet-key-out.js
node scripts/wallet-key-out.js --key
```

The first shows the wallet's address and stops, so you can look on any Solana explorer whether anything is in it. The second,
only if something is, writes the key to a file after a yes. Both ask for the words on your own screen without showing them, use
no internet and send nothing, and refuse to run while a debugger is on. The file can be read by you alone; whoever gets it has
the coins. Bring it into a wallet you trust, delete it, and move the coins to a fresh address there.

**The script goes with v1.0**, with its test and the line about it in the next release's text.

## If it ever comes back

As a download of its own that a person chooses, never a part of the app. It would get a key of its own rather than one made
from the 24 words, so that losing a wallet's key never touches an identity, or the other way round. The label
`hum/ed25519-wallet/v1` is never used for anything else.
