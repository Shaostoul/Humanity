# What does each app and game store ask before HumanityOS can be in it?

**Research date: 1 January 2027 (Pacific).** An addition to
[the finding of 14 November 2026](2026-11-14-app-distribution-costs.md), which read what Microsoft, Apple, Google and Flathub
charge and require. That one stands; this one adds the game stores and reads the rules on chat, coins, payments and AI again.

**I am not a lawyer, and this is not legal advice.** It is a reading by an AI working on the project.

## The question

Which stores could carry HumanityOS, and what does each one ask of one person without a company, for a free, open-source app that
holds a game, a chat between people, tips to the project, much AI-made work and a wallet?

The operator, 1 January 2027: "What apps stores should we get on and what do we have to do to actually get on then? Google,
Apple, Steam? GoG? Something else?"

## Short answer

1. **Nothing we do for a store is wasted on the next,** because they ask for nearly the same: no wallet, no updater of our own, no
   other way to pay, a way to report and block, rules, a privacy page, pictures, and honest words about AI.
2. **itch.io is the easiest:** free, no waiting, tips allowed, any kind of project. It needs an AI tag and a larger size limit,
   which they give on request.
3. **Steam reaches the most players:** 100 US dollars, at least 21 days, a page that says "coming soon" for two weeks, and the
   operator's legal name, bank account and tax form. The wallet had to go: coins are where Steam says no. **It left the whole app the
   same day** (`docs/design/wallet.md`), after this was written, so what is said of it below no longer bears on us.
4. **The Microsoft Store is free,** and a download from it shows no warning. If we are a game, the Store alone may update us.
5. **Google Play costs 25 dollars once** and wants 12 testers for 14 days. **Apple costs 99 dollars a year,** and there is no app
   for iPhone yet.
6. **GOG chooses by hand,** and asks to be shown a game when it is nearly finished.
7. **Flathub is hard for us:** its request and its packaging file may not be made by an AI, and it does not want machine translations.

## How each finding is recorded

Each says where it stands, in our own words with the rule's number. Read the source itself before relying on a detail: some of
these pages were read through a tool that sums them up, and those lines are marked *(summed up)*.

## 1. Steam

Pages: partner.steamgames.com/doc/gettingstarted/[onboarding](https://partner.steamgames.com/doc/gettingstarted/onboarding),
[appfee](https://partner.steamgames.com/doc/gettingstarted/appfee),
[contentsurvey](https://partner.steamgames.com/doc/gettingstarted/contentsurvey),
[releasing](https://partner.steamgames.com/doc/store/releasing),
[microtransactions](https://partner.steamgames.com/doc/features/microtransactions),
[pictures](https://partner.steamgames.com/doc/store/assets/standard), [trailer](https://partner.steamgames.com/doc/store/trailer).

- **Money.** 100 US dollars for each app, not refunded, given back once it has earned 1,000 dollars. Nothing read says that a free
  game is spared, so ours would not get it back.
- **Time.** 21 days between paying and the first release; the "coming soon" page public for two weeks at least; one to five
  working days for each of the two reviews; up to 30 days for the tax check.
- **Who.** One person can join as a sole proprietor: legal first and last name, no alias, a bank account in that name, a US tax
  form. Whether the store shows that name is not said on the pages read.
- **Coins.** Rule 13 of what may not be published: "applications built on blockchain technology that issue or allow exchange of
  cryptocurrencies or NFTs". A wallet that only its owner controls is not named; sending coins is close enough to leave it out.
- **AI.** A form asks what was made with AI beforehand (pictures, sound, words) and what is made while playing. The second kind
  needs safeguards.
- **Paying.** What is sold in the game goes through Steam's own way of paying. Links to tips elsewhere are not mentioned.
- **What kind of program.** Steam says it mainly takes games; other software only of certain kinds, and chat is not one. So we
  come as the game, with the tools in it.
- **Pictures.** 920 by 430, 462 by 174, 1232 by 706 and 748 by 896 pixels; five or more screenshots of 1920 by 1080; a film is
  required (1920 by 1080, H.264). *(partly summed up)*

## 2. Microsoft Store

[Store policies 7.20, in force since 22 October 2026](https://learn.microsoft.com/en-us/windows/apps/publish/store-policies);
[accounts](https://learn.microsoft.com/en-us/windows/apps/publish/partner-center/open-a-developer-account);
[pictures](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/screenshots-and-images).

- **Money and who.** Free for one person, with an ID and a selfie, published under one's own name.
- **Game or not (10.2.5, 10.2.9).** A game is installed and updated by the Store only. A program that is not a game may instead
  be a link to a signed installer. We hold a game, so we plan for the first.
- **The 24 words (10.8.3).** An app of a private person may not need financial information for its main use, and the list names
  private keys and recovery phrases. Our words are who somebody is, not money, but a wallet can be made from them. Without the
  wallet nothing financial hangs on them. **Nobody at Microsoft has confirmed that reading.**
- **Tips (10.8.1, 10.8.2).** A gift with nothing in return may go through another secure service. A gift that unlocks something has
  to go through the Store, so the supporters' thank-yous would be missing there.
- **What people write (11.12).** Rules in the app and on the website, a way to report, and removing what breaks them. Pictures
  and words in the listing fit a rating of about 10 to 12 years (11.1).
- **AI (11.16).** Only what the app makes live: declared, with a way to report it.

## 3. Google Play

Google's help pages, by number: [14151465](https://support.google.com/googleplay/android-developer/answer/14151465) (testers),
[6112435](https://support.google.com/googleplay/android-developer/answer/6112435) (account),
[13628312](https://support.google.com/googleplay/android-developer/answer/13628312) (what is shown),
[16329703](https://support.google.com/googleplay/android-developer/answer/16329703) (coins),
[9876937](https://support.google.com/googleplay/android-developer/answer/9876937) (what people write),
[9858738](https://support.google.com/googleplay/android-developer/answer/9858738) (paying),
[9888379](https://support.google.com/googleplay/android-developer/answer/9888379) (updates),
[9866151](https://support.google.com/googleplay/android-developer/answer/9866151) (pictures).

- **Money, time, who.** 25 dollars once; 12 testers for 14 days in a row, then about a week. Legal name, country and an e-mail
  address are shown; the street address only if the app earns money.
- **Updates.** Only through Play, and no program code from elsewhere. That rules out our own updater and the AI programs the app
  can fetch.
- **A connection that stays open** needs a declared reason, and no listed reason is chat.
- **What people write.** Accepting terms before the first message, reporting and blocking.
- **Tips.** Charity gifts are free of Google's way of paying; a plain tip to a project is not mentioned. Leave it out.
- **Wallet.** It can be declared; what the US asks of one is not clear. Leave it out.
- **Pictures.** An icon of 512 by 512, a banner of 1024 by 500, two to eight screenshots.

## 4. Apple App Store

[Review guidelines](https://developer.apple.com/app-store/review/guidelines/),
[joining](https://developer.apple.com/programs/enroll/), [the waiver](https://developer.apple.com/support/fee-waiver/),
[pictures](https://developer.apple.com/help/app-store-connect/reference/screenshot-specifications/).

- **Money and who.** 99 dollars a year; the legal name is shown as the seller. Only charities, schools and governments are spared.
- **What people write (1.2).** A filter, a way to report with quick answers, blocking, and a way to reach us.
- **Code (2.5.2).** Nothing that adds to the app later. **Wallet (3.1.5):** only for organisations *(summed up)*. **Account
  (5.1.1):** it can be deleted in the app *(summed up)*. **More than a website (4.2)** *(summed up)*.

## 5. itch.io

[Getting started](https://itch.io/docs/creators/getting-started), [quality](https://itch.io/docs/creators/quality-guidelines),
[questions](https://itch.io/docs/creators/faq), [their upload tool](https://itch.io/docs/butler/pushing).

- Free; one chooses what share itch.io gets. Price 0 with tips is a normal way to offer something. Any kind of project.
- New accounts have a size limit, raised on request; their own upload tool takes builds up to 30 GB.
- What was made with AI is said on the page's own form.

## 6. Flathub, Meta Quest and the rest

- **Flathub** ([requirements](https://docs.flathub.org/docs/for-app-authors/requirements),
  [handing in](https://docs.flathub.org/docs/for-app-authors/submission)). Free, and built wholly from source. AI-made code has
  to be declared, with which parts and how much. The packaging file may hold nothing an AI wrote, and an AI may not open the
  request or answer in it. Very new apps are generally not taken, nor machine translations, and most of our languages are that.
- **Meta Quest** ([requirements](https://developers.meta.com/horizon/resources/publish-quest-req/)). The app under 1 GB, a form to
  report people, a privacy page. There is a column for flat apps; we have nothing for the headset.
- **winget** ([packages](https://learn.microsoft.com/en-us/windows/package-manager/package/)). Microsoft's installer takes a small
  text file on GitHub that points to our own download. Free.
- **Homebrew on the Mac** ([what it takes](https://docs.brew.sh/Acceptable-Casks)). The app has to pass Apple's check, which costs
  99 dollars a year. Not now.
- **Samsung** ([guide](https://developer.samsung.com/galaxy-store/distribution-guide.html)). No app that updates itself (1.1.8); a
  way to report; a privacy page.

## What is still unknown, and what would settle it

- **Is a free game's 100 dollars ever given back by Steam, and is the legal name shown?** Steam's own help desk, or the sign-up.
- **May a game on Steam or Google Play link to tips elsewhere?** Until somebody there says yes, the store edition has no such link.
- **Does Microsoft count words that are only an identity as a "recovery phrase" under 10.8.3?** Ask before handing in.
- **Epic's rules in full.** From a search only: 100 dollars given back from sales, play across the PC stores for games with several
  players, achievements if the game has them elsewhere.
- **GOG's terms.** Its [help page](https://support.gog.com/hc/en-us/articles/11382878039197-Releasing-your-game-on-GOG-FAQ), read through a
  search, says to hand in a game that is nearly final, and that GOG gets in touch if it wants it.
- **Does a listing bring a duty to ask for somebody's age?** [The finding of 10 October 2026](2026-10-10-california-ab-1043-age-signals.md)
  says very likely, since today.

## Sources that could not be reached

- `https://dev.epicgames.com/docs/epic-games-store/requirements-guidelines/requirements-and-guidelines` and
  `https://dev.epicgames.com/docs/epic-games-store/store-presence/store-page-assets-guidelines`: not found (404).
- `https://store.epicgames.com/en-US/distribution`: refused (403).
- `https://www.gog.com/indie`: answered with the shop's empty page, without its words.
- `https://snapcraft.io/docs/releasing-your-app`: answered with nothing.
- f-droid.org: not tried, it does not want to be read by AI.

## What it means for HumanityOS

### Certain (stated by the sources above)

- No store read here allows everything the app does today. Our own updater is ruled out by Google, by Samsung, and by Microsoft for
  games; the wallet by Apple for one person.
- Where people write to each other, Google, Apple and Microsoft ask for a way to report, Google and Microsoft for rules, and Google
  and Apple for blocking. The app has all three (`docs/design/blocking-and-safe-mode.md`). Apple also asks for a filter.
- Every sign-up with money, an ID, a bank account or a tax form is a step only the operator can do.

### Judgement calls (the project's own reading; a lawyer could disagree)

- One store edition without wallet, coin, tips and updater fits every store read. An edition for each store would be more work
  for little.
- Steam as a game, not as a tool: its list of other software does not hold us.
- itch.io first, because it costs nothing and nobody has to be asked; Steam and Microsoft when the looks are ready.

**The plan that follows from this:** [platforms.md](../../design/platforms.md), "One page: every device and every store".
