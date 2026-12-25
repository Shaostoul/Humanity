# A small language game: how open projects do it, and what is known to work (read 2026-12-25)

**Research date: 2026-12-25.** Each page below was read that day, and what it says is in our own words
unless quoted. Nothing is built yet. A page was left alone where its site's robots.txt refuses Claude
or AI agents, or where the site itself refused the request.

## The question

One game, four parts, the same cards, rounds of ten in about two minutes on a phone: learn a line,
translate the app, record yourself after a native speaker, and talk with a partner. How do existing
open projects do each, and what is known to work?

## A. Spaced repetition

| Method | License of the code read | What the authors measured |
|---|---|---|
| Leitner boxes | A method, no code needed | Duolingo's [2016 paper](https://aclanthology.org/P16-1174.pdf): right answer moves a card to a longer box (1, 2, 4, 8, 16 days), wrong to a shorter one. It was Duolingo's method then, and ranked recalled against forgotten best of those tried; their fitted model cut prediction error by at least 45% against it |
| SM-2 | License not stated on the page | The [author's 1990 text](https://super-memory.org/english/ol/sm2.htm): intervals 1 day, 6 days, then times an ease factor (start 2.5, floor 1.3) set from a 0 to 5 self-grade |
| Half-life regression | [MIT](https://github.com/duolingo/halflife-regression) | Needs large review logs to fit. Their live test reports 12% more daily engagement, with less practice and slightly more new lessons |
| FSRS | [fsrs-rs](https://github.com/open-spaced-repetition/fsrs-rs) (Rust) BSD-3-Clause, [rs-fsrs](https://github.com/open-spaced-repetition/rs-fsrs) (Rust, scheduler only) MIT, [ts-fsrs](https://github.com/open-spaced-repetition/ts-fsrs) (TypeScript) MIT | All three pushed between July and December 2026. The project's [own benchmark](https://github.com/open-spaced-repetition/srs-benchmark) (about 350 million Anki reviews scored) predicts recall |

In that benchmark (log loss, lower is better, no same-day reviews): FSRS-7 fitted to the person 0.337,
FSRS-7 untuned 0.362, a zero-setting moving average of recent results 0.337, half-life regression 0.469.
It measures how well forgetting is predicted, not how much a learner learns, and Leitner and SM-2 are
not in its tables. fsrs-rs is FSRS-6 and also trains parameters; ts-fsrs defaults to FSRS-7.

**Simplest that works offline, in one sentence:** "Get it right and you see it after twice as long; miss
it and it comes back soon."

## B. Courses and apps

| Project | License | Alive? | What to learn or reuse |
|---|---|---|---|
| [LibreLingo](https://github.com/kantord/LibreLingo) | AGPL-3.0; authors choose each course's license | No. Archived 2026-06-19, last release 2022 | Courses as YAML text files. Its README names a fork, LibreLingoRelive (not read) |
| [Anki](https://github.com/ankitects/anki/blob/main/LICENSE) | AGPL-3.0 or later, parts BSD-3 | Yes, release 26.11 on 2026-12-09 | Scheduler behavior. Shared decks: not read (robots.txt disallows the pages) |
| Duolingo | Closed; the paper's code is MIT | Yes | Only the paper above |
| [Common Voice](https://github.com/common-voice/common-voice) | Code MPL-2.0; recordings and sentences CC0 | Yes, pushed 2026-12-24 | See below |
| [Lingua Libre](https://commons.wikimedia.org/wiki/Commons:Lingua_Libre) | Old recorder [GPL-2.0](https://github.com/lingua-libre/RecordWizard); license per file | Yes, rebuilt in 2026 | See below |
| [Tatoeba](https://tatoeba.org/en/terms_of_use) | Code AGPL-3.0; text CC BY 2.0 FR; audio varies | Yes, pushed 2026-12-24 | Sentences with translations; check each audio license |

**Common Voice.** A recording counts when [two separate people say yes](https://github.com/common-voice/common-voice/blob/main/web/locales/common-voice/en/pages/about.ftl);
two no votes retire it. A sentence also needs two upvotes. No account is needed. Its
[terms](https://github.com/mozilla/legal-docs/blob/main/en/common_voice_terms.md) put recordings in the
public domain (CC0) and require parental consent and supervision for those "19 or under". Deleting an
account can keep the voice clips; removal from the dataset is [a request that is reviewed](https://github.com/common-voice/common-voice/blob/main/web/locales/common-voice/en/pages/profile/delete.ftl),
and past downloaders are asked to delete. The lesson: a published voice cannot truly be taken back.

**Lingua Libre.** The speaker reads words from a list, and the recorder moves on at the silence
([Wikipedia](https://en.wikipedia.org/wiki/Lingua_Libre)). Before recording, the speaker profile is shown
as public and the speaker chooses a license with the words "I ... irrevocably grant anyone the right to
use my audio records" ([interface text](https://github.com/lingua-libre/RecordWizard/blob/master/i18n/en.json)).

**Tatoeba.** A sentence has an owner; others comment a correction. A corpus maintainer may change it
[after two weeks without objection](https://en.wiki.tatoeba.org/articles/show/corpus-maintainers), and
"correct sentences should not be changed". The higher roles are applied for;
[advanced contributor](https://en.wiki.tatoeba.org/articles/show/advanced-contributors) generally after at
least two weeks. Sentences marked wrong stay out of the weekly downloads ([FAQ](https://en.wiki.tatoeba.org/articles/show/faq)).

## C. Volunteer translation

| Tool | How a suggestion is accepted | Guard rails |
|---|---|---|
| [Weblate](https://docs.weblate.org/en/latest/workflows.html) (GPL-3.0) | Choice per project: direct edit, one acceptance, votes with a set threshold (example: 2), or separate reviewers | Automatic checks, [blocking a user and rejecting their suggestions](https://docs.weblate.org/en/latest/admin/access.html) |
| [Pontoon](https://github.com/mozilla/pontoon/blob/main/documentation/docs/localizer/translate.md) (BSD-3) | New people only suggest; one appointed translator approves | Errors and warnings from automatic checks; [roles per language](https://github.com/mozilla/pontoon/blob/main/documentation/docs/localizer/users.md) |
| [Crowdin](https://support.crowdin.com/online-editor/) (closed) | Plus and minus votes rank suggestions; a proofreader approves | QA checks |
| [MediaWiki Translate](https://www.mediawiki.org/wiki/Help:Extension:Translate/Quality_assurance) | Reviewers other than the author mark it; the count of reviewers is shown | Context notes per message |

**What is reported to go wrong:**

- **Machine text by people who cannot read it.** Greenlandic Wikipedia was
  [closed in September 2025](https://meta.wikimedia.org/wiki/Proposals_for_closing_projects/Closure_of_Greenlandic_Wikipedia):
  about 60,000 speakers, almost none of them editing, machine output that "has frequently produced
  nonsense", and one non-native admin cleaning up. The thread also records that outsiders' votes to keep
  it did not bring anyone to maintain it.
- **One confident non-speaker.** [Scots Wikipedia](https://en.wikipedia.org/wiki/Scots_Wikipedia): an
  American teenager who did not speak Scots wrote at least 20,000 articles, found out in 2020.
- **Attacks.** translatewiki.net [reported in 2018](https://phabricator.wikimedia.org/phame/post/view/121/translatewiki.net_security_incident/)
  attempts to insert script, threats and pornography.
- **Repeated poor work.** WordPress translators [answer it in steps](https://make.wordpress.org/polyglots/handbook/for-editors/translation-collaboration-team-building-tips/supporting-quality-how-we-handle-repeated-low-quality-translations/):
  private feedback, public warning, temporary block.

We found no documented case of a vote being gamed on these four tools. That is not proof it does not happen.

## D. Talking with a partner

- [Tandem](https://tandem.net/pages/faq) reviews each application and rejects under 16s. Report and block are
  built in, and the reported person [is not told who reported](https://tandem.net/pages/psa). It warns against
  moving to another app, sharing contact details and requests for money, and says it
  [is not a dating app](https://tandem.net/blog/tandem-community-principles).
- [HelloTalk](https://www.hellotalk.com/en/safety): report and block, moderation by software and people,
  no dating, some features age-restricted.
- [CEOP](https://www.ceopeducation.co.uk/parents/articles/gaming) (UK police child protection): in-game chat
  carries risk of adults seeking contact with children, abuse in live chat, and requests to move somewhere
  unmoderated. Know how to block and report.
- [NCMEC](https://www.missingkids.org/netsmartz/topics/gaming) (US): players met in games may ask for personal
  information or pictures; keep personal details private.

**The common minimum:** block and report in reach, no personal details, no moving a stranger off a moderated
place, no dating, and a real decision about age. None of them says matching both ways is enough for a child.

## E. What works for beginners

| Finding in one sentence | Source |
|---|---|
| Being tested beat rereading after days, though rereading felt surer and won at 5 minutes | [Roediger and Karpicke 2006](https://doi.org/10.1111/j.1467-9280.2006.01693.x) |
| For foreign vocabulary, continuing to test a word after the first success helped a lot; more study did not | [Karpicke and Roediger 2008](https://doi.org/10.1126/science.1152408) |
| Practice testing and spreading practice out rated "high utility" across ages | [Dunlosky and others 2013](https://doi.org/10.1177/1529100612453266) |
| In second languages spacing had a medium to large effect; longer gaps won later, and growing gaps equalled even ones | [Kim and Webb 2022](https://doi.org/10.1111/lang.12479) |
| For grammar, understanding practice gave an early lead for understanding; producing practice was better later for producing | [Shintani and others 2013](https://doi.org/10.1111/lang.12001) |
| Pronunciation teaching works, more with longer courses and with feedback | [Lee, Jang and Plonsky 2015](https://doi.org/10.1093/applin/amu040) |
| A shown unbroken streak raises return visits, and a shown broken one lowers them; being able to repair it softens this | [Silverman and Barasch 2022](https://doi.org/10.1093/jcr/ucac029) |
| Some learners fixate on points and ranks and learn less (forum posts and 15 interviews, not an experiment) | [arXiv 2203.16175](https://arxiv.org/abs/2203.16175) |

These abstracts were read through the [OpenAlex](https://openalex.org) index (the arXiv one on arXiv), not the
full papers. "Hearing first" rests only on the grammar study. We read no controlled study of bare record and
compare: feedback helps, and self-comparison alone is unproven. We read no study of speed scores.

## F. Languages with few speakers

| Project | Who decides | License |
|---|---|---|
| [Living Dictionaries](https://livingdictionaries.app/terms) | Managers choose public or unlisted (anyone with the link can still read); a community may demand removal; users 13+; no generated words | [Code](https://github.com/livingtongues/living-dictionaries/blob/main/LICENSE): GPL-3.0 plus Commons Clause, which forbids selling, so not open source in the usual sense |
| [FirstVoices](https://fpcc.ca/stories/firstvoices/) (FPCC's page) | "Data is owned by communities"; public and private archives | Says open source; license not checked (firstvoices.com refuses Claude) |
| [Mukurtu CMS](https://github.com/MukurtuCMS/Mukurtu-CMS) | Access control over private files | GPL-3.0 or later |
| [Local Contexts TK Labels](https://localcontexts.org/labels/traditional-knowledge-labels/) | Communities state sharing rules (sacred, seasonal, gendered material) | Labels, not a software license |
| SIL [FieldWorks](https://software.sil.org/fieldworks/), [SayMore](https://software.sil.org/saymore/), [The Combine](https://software.sil.org/thecombine/) | Desktop dictionary and recording tools; The Combine gathers words with a community | LGPL (FieldWorks), MIT (SayMore, The Combine) |

## Not read, or not confirmed

- Refused Claude or AI agents, so left alone: firstvoices.com, europepmc.org, codeberg.org, sagepub,
  Common Sense Media, MIT Technology Review, GIDA (CARE principles), UNESCO, pontoon.mozilla.org.
- Refused the request: translatewiki.net, NSPCC, Internet Matters, Australia's eSafety, Ofcom. PubMed showed a
  browser check. mukurtu.org and archive.lingualibre.org did not connect.
- Not confirmed: SM-2's reuse terms; Anki's shared deck terms; the license of the new Lingua Libre code; a
  current Common Voice consent screen beyond the terms and privacy notice; any speed or size on a phone.

## What follows for a small game

1. Schedule with five Leitner boxes (1, 2, 4, 8, 16 days), a miss going back and returning in the same
   sitting. One sentence, offline, no data needed ([Duolingo paper](https://aclanthology.org/P16-1174.pdf)).
2. Keep every answer with its date, so FSRS (MIT, BSD-3) can replace the boxes later ([benchmark](https://github.com/open-spaced-repetition/srs-benchmark)).
3. Ask for the answer before showing it, and keep asking after the first success ([Karpicke and Roediger](https://doi.org/10.1126/science.1152408)).
4. Start by hearing and picking the meaning, then ask the person to produce ([Shintani](https://doi.org/10.1111/lang.12001)).
5. Short rounds across days. No speed score, no ranks, no streak that can break; show what was learned
   ([Kim and Webb](https://doi.org/10.1111/lang.12479), [Silverman and Barasch](https://doi.org/10.1093/jcr/ucac029)).
6. After record and compare, offer a listener's answer when one wants it, and never claim the app judged the
   sound ([Lee and others](https://doi.org/10.1093/applin/amu040)).
7. A learner's own recording stays on the device; publishing one is a separate choice that says it cannot
   truly be withdrawn ([Common Voice](https://github.com/common-voice/common-voice/blob/main/web/locales/common-voice/en/pages/profile/delete.ftl)).
8. A line or a recording needs two independent people besides its author; two rejections retire it
   ([Common Voice](https://github.com/common-voice/common-voice/blob/main/web/locales/common-voice/en/pages/about.ftl), [Weblate](https://docs.weblate.org/en/latest/workflows.html)).
9. Only people who speak a language decide its lines, and a language with too few stays marked unchecked;
   never fill it with machine text ([Greenlandic](https://meta.wikimedia.org/wiki/Proposals_for_closing_projects/Closure_of_Greenlandic_Wikipedia), [Scots](https://en.wikipedia.org/wiki/Scots_Wikipedia)).
10. Run automatic checks (placeholders, links, script) before anyone votes, rate-limit newcomers, and be able
    to remove all of one person's suggestions at once ([Weblate](https://docs.weblate.org/en/latest/admin/access.html), [translatewiki](https://phabricator.wikimedia.org/phame/post/view/121/translatewiki.net_security_incident/)).
11. Correct with a comment first and a change only after a wait; do not restyle a correct line
    ([Tatoeba](https://en.wiki.tatoeba.org/articles/show/corpus-maintainers)).
12. Talk starts only on two yeses, in writing by default, with block and report on every screen, no
    reporter named, and no dating ([Tandem](https://tandem.net/pages/psa), [HelloTalk](https://www.hellotalk.com/en/safety)).
13. No matching of adults with children, and no stranger voice for anyone under 16 until a real child-safety
    design exists. This is our choice, stricter than the [Tandem](https://tandem.net/pages/faq) age bar, drawn from [CEOP](https://www.ceopeducation.co.uk/parents/articles/gaming).
14. A community decides what of its language is public, can take it back from our servers, and is told what
    copies cannot be recalled ([Living Dictionaries](https://livingdictionaries.app/terms), [TK Labels](https://localcontexts.org/labels/traditional-knowledge-labels/)).
