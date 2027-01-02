# Does the Install button make HumanityOS an "application store" under California's age-signal law?

**Research date: 1 January 2027 (Pacific), the day the law took effect.** An addition to
[the finding of 10 October 2026](2026-10-10-california-ab-1043-age-signals.md), which asked whether HumanityOS is an app in
somebody else's store, and to section 2.10 of
[the finding on the Install button](2026-10-19-tools-page-install-launch-and-icons.md). Both stand.

**I am not a lawyer, and this is not legal advice.** It is a reading by an AI working on the project.

## The question

On Windows, the Apps page can install other people's programs: a person clicks Install, agrees, and the app has winget
(Microsoft's installer) do it. Is that a "covered application store", and if it might be, what follows from today?

## Short answer

1. **Nobody has settled it.** The button is more likely outside than inside, but not clearly outside.
2. **If it is inside, a duty runs from today,** with no later date for stores: ask the operating system for an age signal.
3. **A button that only opens the maker's own page is the safest form.** Copying the command is nearly as safe. "Off by default"
   changes nothing.
4. **A place that sells physical goods and no programs is not touched.** The law says so itself.

## The text in force

**Source:** California Civil Code 1798.500 to 1798.505, <https://leginfo.legislature.ca.gov>, read today. The code pages now show
the amended text, marked "Amended by Stats. 2026, Ch. 184" and "Effective January 1, 2027."

- **The store,** 1798.500(e)(1): "a publicly available internet website, software application, online service, or platform that
  distributes and facilitates the download of applications from third-party developers to users".
- **Its duties,** 1798.501(c): "(1) Request a signal from the user’s operating system provider. (2) Provide the signal received
  pursuant to paragraph (1) to a developer upon request."
- **Asking without need is forbidden,** 1798.501(e): "A person shall not request a signal with respect to a particular user from an
  operating system provider or a covered application store if not required to do so".
- **Not covered,** 1798.504(f)(3): "The delivery or use of a physical product."

## 1. Is the button inside?

- **Towards inside:** the app is a public program, it lists other people's programs, and its button starts the download. That
  "facilitates". To the person clicking, it looks much like a store.
- **Towards outside:** the law says "distributes and facilitates", so both are needed. HumanityOS holds and sends no file:
  winget fetches it from the address in Microsoft's list, usually the maker's own. And passing a signal to makers "upon request" supposes dealings with them that we do not have.
- **Nothing official was found.** The Attorney General's own site search, run today, has no result for "Digital Age Assurance" or for
  "covered application store". Web searches found no guidance, no newer bill, no statement by the bill's author on installers
  like winget, and no lawsuit against this law. That is a search, not proof.

## 2. If it is inside

- **First duty, from today:** ask the operating system for the signal for each person who uses the store (1798.501(c)(1)). The law
  is "operative on January 1, 2027" (1798.505).
- **1 July 2027 is not our date.** It is for makers of operating systems, for devices set up before today, and for developers, for
  apps downloaded before today (1798.502). Stores are not named there.
- **Honest attempts help only a little.** A store "that makes a good faith effort to comply" is not liable "for an erroneous signal"
  or for what a developer does with it (1798.503(b)). We read that as covering a wrong answer, not never having asked.
- **Asking "to be safe" is not safe,** because of 1798.501(e): if no duty applies to us, asking is itself a breach.
- **Who can act:** only the Attorney General: a court order, and up to 2,500 dollars per affected child if negligent, 7,500 if
  intentional (1798.503(a)).
- **It may not even work on Windows:** Microsoft's interface wants an app package and a Microsoft account (October finding, 5.1).
  Ours is a plain program.

## 3. What takes us outside?

| Form | Outside? | Why |
| --- | --- | --- |
| The button opens the maker's own page | **Yes, as clearly as the text allows** | We send no file and start no download. Only a very wide reading of "facilitates" remains, and "distributes" is missing |
| The button copies the winget command | **Very likely** | The person runs Microsoft's program. But we hand over the exact step, so it "facilitates" more than a link |
| The button stays, off by default | **No change** | The law asks what a program does, and has no exception for a setting. Once switched on, the question is back |

## 4. The later shopping place

Not touched, as long as it sells only physical goods: they are excluded by name, and no "application" is downloaded. **If it ever
offers programs, games or other downloads that run, the question of this page returns.**

## Certain, and a reading

- **Certain, from the text:** the words quoted, the dates, who can act, and the exception for physical goods.
- **A reading:** everything about whether winget behind a button "distributes", and the three rows above.
- **Judgement:** let the button open the maker's page until this is clear. The cost is small: the page already has "Website"
  and, for many programs, "Download page". What is lost is winget's check that the file is the right one, so the words beside
  the button should say to download only from the maker.

## Still unknown, and not reached

- **Whether "distributes" needs the store to send the file itself.** Settled by a lawyer, or by a written question from the operator
  to the Attorney General or the bill's author.
- **The Attorney General's draft rules for another law (SB 976)** mention this act, by a search engine's summary. They are a PDF
  file and were not downloaded.
- State court files were not searched. Other states' laws on app stores (Texas and Utah have some) are not part of this page.

*I am not a lawyer, and this is not legal advice.*
