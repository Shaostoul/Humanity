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
script gives the key in the form other Solana wallets take:

```
node scripts/wallet-key-out.js
```

It runs on your own computer, uses no internet and sends nothing. It shows the wallet's address first, so you can look
on any Solana explorer whether anything is in it, and only then offers to write the key to a file. Whoever has that file
has the coins: bring it into a wallet you trust, move the coins to a fresh address there, and delete the file.

## If it ever comes back

As a download of its own that a person chooses, never a part of the app. It would get a key of its own rather than one made
from the 24 words, so that losing a wallet's key never touches an identity, or the other way round. The label
`hum/ed25519-wallet/v1` is never used for anything else.
