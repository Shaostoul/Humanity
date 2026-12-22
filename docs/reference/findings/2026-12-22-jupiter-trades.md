# May the Wallet page trade one coin for another through Jupiter?

**Research date: 22 December 2026 (Pacific).** Both pages below were read that day. Neither shows a
date of its own, so a later reader can only compare the quoted words.

**I am not a lawyer, and this is not legal advice.** It is a reading of public terms by an AI working
on the project, and nobody qualified has reviewed it.

## The question

May HumanityOS's Wallet page trade coins through Jupiter's service?

**The setting.** Until 2026-12-22 the website's Wallet had a Swap tab built on Jupiter, a service that finds the best
price for trading one Solana coin for another. It never worked: the address it asked
(`quote-api.jup.ag`) is closed (Jupiter's changelog lists "Quote V6" among its August 2025 closures),
and the page looked up the wrong side of the trade (BUG-636). Jupiter has a newer address.

## The short answer

**No, not as HumanityOS is.** The app is free software anyone may use, copy and host, anywhere, and it
watches nobody. Jupiter's terms leave out people in the United States and several other countries,
forbid passing their service on to third parties, and require whoever builds on it to screen and
monitor every wallet. This is a **platform holder's rule**: no law or patent named here stops it.

## Finding 1: whole countries are left out

**Source:** Jupiter, Terms of Use, <https://developers.jup.ag/docs/legal/terms-of-use> (no date shown).

"Jupiter does not interact with digital wallets located in, established in, or a resident of the
United States, the Republic of China, Singapore, Myanmar (Burma)," and the list goes on. The project's
own maintainer is in the United States.

## Finding 2: it may be built with, not passed on, and wallets must be watched

**Source:** Jupiter, SDK & API License Agreement,
<https://developers.jup.ag/docs/legal/sdk-api-license-agreement> (no date shown). Its preamble brings
in the Terms, "which terms shall also govern your use of the Service".

- 2.1, what is allowed: "solely for the purpose of Licensee’s internal development efforts to develop
  products or services integrating the API and/or SDK"
- 2.2: "Licensee shall have no right to distribute, license (whether or not through multiple tiers) or
  otherwise transfer the API or SDK to any third party."
- 7.3, a duty of whoever builds on it: "(b) perform transaction screening and monitoring of all digital
  wallets interacting with the Client’s Product"

## What is still unknown, and what would settle it

- Whether Jupiter would agree to something else in writing. Asking them would settle it.
- Other trading services on Solana, and their terms. None was read.
- What the law asks of a page that offers trades. Not needed while the terms already say no.

## Sources that could not be reached

None: both pages opened.

## What this means for the project

**Certain, from the sources:** the terms leave out the maintainer's own country and require watching
every wallet, which a private-by-design app hosted by anybody cannot do.

**A judgement call:** the Swap form is gone, and the tab and the Wallet Guide say why, naming it as
Jupiter's rule and not a law. A trade can be made at an exchange. If trading is wanted later, look
for a service, or an on-chain program used directly, whose terms fit free software, and write a new
finding.

**Again: this is a reading of public terms by an AI, not legal advice.**
