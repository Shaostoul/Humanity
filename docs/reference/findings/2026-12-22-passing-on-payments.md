# May a HumanityOS server pass on a crypto payment that a person made and signed themselves?

**Research date: 22 December 2026 (Pacific).** Every source below was read that day, and each
carries its own date. The United States' treatment of crypto software moved in 2025 and a bill about
this very question is before Congress: if you are reading this later, look at Finding 5 again first.

**I am not a lawyer, and this is not legal advice.** It is a reading of public legal sources by an AI
working on the project, and nobody qualified has reviewed it. What the project should do is marked
as a judgement call, kept apart from what the sources say.

## The question

Is someone who runs a HumanityOS server a "money transmitter", who has to register and be licensed,
because the server passes on to Solana a payment that a person made and signed on their own device?

**The setting.** The Wallet page on the website keeps a person's Solana key on their own device. It builds a payment
there and signs it there. Solana's public servers refuse requests from a browser (BUG-636), so the
signed payment has to be passed on by something else: the server the page came from. That server
never holds a key or any money, and it cannot change a signed payment (one changed letter breaks the
signature), but it does carry it, and it could decline to.

## The short answer

**Under the United States' federal guidance, most likely not, but it is not settled, and it is not
the same everywhere.** The guidance turns on who owns and controls the money, and the server does
neither (Findings 1 and 2). But the regulation says each case depends on its "facts and
circumstances", the criminal statute is written more broadly than the guidance (Finding 3), and the
Justice Department's present restraint is a policy it can change (Finding 4). State law and other
countries' law were not researched. So this is a decision for the person who runs a server, not one
the software should make for them: the feature is off until they turn it on.

## Finding 1: FinCEN's guidance asks who controls the money

**Source:** FinCEN, "Application of FinCEN's Regulations to Certain Business Models Involving
Convertible Virtual Currencies", FIN-2019-G001, issued May 9, 2019,
<https://www.fincen.gov/system/files/2019-05/FinCEN%20Guidance%20CVC%20FINAL%20508.pdf>.

- Section 4.2, on wallets: "The regulatory treatment of such intermediaries depends on four
  criteria: (a) who owns the value; (b) where the value is stored; (c) whether the owner interacts
  directly with the payment system where the CVC runs; and, (d) whether the person acting as
  intermediary has total independent control over the value."
- Section 4.2.1: "Unhosted wallets are software hosted on a person's computer, phone, or other
  device that allow the person to store and conduct transactions in CVC. Unhosted wallets do not
  require an additional third party to conduct transactions."
- Section 4.2.2, on a provider that holds one of several keys, says such a provider "is not a money
  transmitter because it does not accept and transmit value."
- Section 4.5.1(b): "suppliers of tools (communications, hardware, or software) that may be utilized
  in money transmission, like anonymizing software, are engaged in trade and not money transmission."

**The part that points the other way.** The same guidance, section 4.4, on programs that run without
a company: "when DApps perform money transmission, the definition of money transmitter will apply to
the DApp, the owners/operators of the DApp, or both." And criterion (c) above is weaker here than
for a wallet that talks to Solana itself: the person's payment goes through a third party, the server.

## Finding 2: the regulation excludes communication services, and decides case by case

**Source:** 31 CFR 1010.100(ff)(5), read at Cornell's Legal Information Institute,
<https://www.law.cornell.edu/cfr/text/31/1010.100> (it notes an amendment at 89 FR 72274, delayed to
Jan. 1, 2028 at 91 FR 36).

- (ii): "Whether a person is a money transmitter as described in this section is a matter of facts and
  circumstances. The term “money transmitter” shall not include a person that only: (A) Provides the
  delivery, communication, or network access services used by a money transmitter to support money
  transmission services;"
- (i)(B), the wide end of the definition: "Any other person engaged in the transfer of funds."

The exclusion speaks of services used **by a money transmitter**. A person paying from their own
wallet is not one, so the words do not fit this case exactly, although the reason behind them does.

## Finding 3: the criminal statute is written more broadly

**Source:** 18 U.S.C. 1960, read at Cornell's Legal Information Institute,
<https://www.law.cornell.edu/uscode/text/18/1960>.

- (b)(2): "the term “money transmitting” includes transferring funds on behalf of the public by any
  and all means"
- (b)(1)(A) reaches a business run without a licence where a State requires one.

Nothing in those words asks who controls the money. That is why Finding 1 does not settle it alone.

## Finding 4: the Justice Department says it will hold back, as a policy

**Source:** Deputy Attorney General, "Ending Regulation By Prosecution", April 7, 2025,
<https://www.justice.gov/dag/media/1395781/dl>.

- "the Department will no longer target virtual currency exchanges, mixing and tumbling services, and
  offline wallets for the acts of their end users or unwitting violations of regulations-except to
  the extent the investigation is consistent with the priorities articulated in the following
  paragraphs."
- It tells prosecutors not to charge unlicensed money transmitting under 1960(b)(1)(A) and (B)
  "unless there is evidence that the defendant knew of the licensing or registration requirement at
  issue and violated such a requirement willfully."
- And its limits: this "is not required by law, but is being imposed as a matter of discretion", and
  the memo "may not be relied upon to create any right or benefit".

## Finding 5: a bill that would settle it has not passed

The Blockchain Regulatory Certainty Act would say that someone who does not control other people's
money is not a money transmitter. As search results showed it on 22 December 2026, S. 3611 was
referred to committee on January 12, 2026 and H.R. 3533 on May 21, 2025. **Its text and status were
not read at the source:** congress.gov refused automated reading (HTTP 403).

## What is still unknown, and what would settle it

- **State law.** Each State licenses money transmission by its own statute. None was read. Reading the
  one where a server's owner lives would settle most of it for them.
- **Other countries**, the European Union's rules on crypto services included. None was read. The same.
- **The recent prosecutions** of people who ran privacy tools for crypto, and what courts said there
  about control. Not read; the opinions are public.
- **Whether a server like this is expected to refuse payments that touch sanctioned addresses.** Not
  researched. The Treasury's sanctions office (OFAC) publishes guidance for crypto businesses.
- **The whole question, for one server:** a lawyer who knows money transmission, shown this page.

## Sources that could not be reached

- <https://www.congress.gov> and <https://www.govtrack.us> (403): the text and the status of S. 3611
  and H.R. 3533 (Finding 5).
- An August 2025 statement by the Justice Department about people who write software: looked for, not
  found.
- FinCEN's older address for the guidance (404); the one in Finding 1 is the current one.

## What this means for the project

**Certain, from the sources:** the server never owns, stores or controls the money; the guidance
makes control the centre of the question; the answer depends on the facts of each case; the
restraint in Finding 4 can be withdrawn.

**A judgement call, not the sources' words:**

1. **Off unless the server's owner turns it on** (`wallet_payments` in `data/server-config.json`).
   Each owner lives under their own law, and the software cannot know which.
2. **Reading is on.** Balances, history and prices move no money for anybody.
3. **Only plain payments are passed on.** The server reads each one and passes on transfers of SOL
   or of a token, one signer, nothing else. That keeps what an owner agrees to small and
   describable. It takes no fee, holds nothing, and keeps no record of who paid whom.
4. **The page says why** when a server does not pass payments on.
5. Whether united-humanity.us turns it on is the operator's decision. Someone who means to run it for
   the public should put this page in front of a lawyer first.

**Again: this is a reading of public sources by an AI, not legal advice.**
