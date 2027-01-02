# May the app hold an unclothed, non-sexual figure of an adult, and does it need an age check?

**Research date: 1 January 2027 (Pacific).** Everything was read on that day unless another date is given.

**I am not a lawyer, and this is not legal advice.** It is a reading by an AI working on the project.

## The question

HumanityOS is open source, and young people use it too. May its source files, or a later anatomy lesson (skin, muscles, organs, bones),
hold an unclothed, plainly non-sexual figure of an adult? The operator asks: "Is the step having an age verification thing that says
'click here if you're over 18 to unlock full human model?'"

**Today's rule stays until the operator changes it:** nobody is drawn barer than in a swimsuit, and a child is always in ordinary clothes
([bodies-from-bones.md](../../design/bodies-from-bones.md)). This finding changes nothing in the app.

**Decided by the operator, 1 January 2027: "Separate download".** If an anatomy lesson is built, it is a download of its own, which the person
chooses. The app itself holds no full figure and no switch for one, and its swimwear rule stays. Nothing is built or scheduled yet.

**The bare form is not meant by this.** That is the clay study the operator asked for on the same day, to judge the shape of the body (Edit look,
Body, "Show the bare form"; in work on that day, not yet in the app). It is smooth and featureless, in one clay color, shows adults only, is
never saved, and only the person themself sees it. It is the "smooth clay figure without details" in the table below.

## Short answer

**No, an "over 18" click is not the step.** The laws read here on age checks are about sexual material, and a schoolbook figure is not
that. Where a law does ask for a check, a click is not enough; where none does, the click adds nothing and makes a lesson look like porn.

**Better: a plain notice, off by default, that asks no age:** "This lesson shows the human body without clothes, as in a schoolbook.
Show it / Not now." **The stores are the harder part:** a hidden switch counts for the rating, and Apple may refuse a full figure.

| Fine | With a notice | Don't |
| --- | --- | --- |
| A smooth clay figure without details | An adult's whole body in a lesson, in a neutral stance, with the parts named | Any unclothed figure of somebody under 18, or a body slider that can make one |
| Muscles, organs and bones | The same figure's files in the public source, with a sentence on what they are for | Poses, lighting, camera or words that make it sexual |
| Swimwear, as today | A version for schools, where the school turns the lesson on | An unclothed body for a player's character, or in chat or multiplayer (the bare form, seen only by the person themself, is not meant) |
| | | A hidden switch that the store was not told about |
| | | Collecting IDs or birthdays for a lesson |

## 1. Which material the laws are about

- **Obscene for everybody: *Miller v. California* (1973).** All three parts must be met. The last is that the work, "taken as a whole, lacks serious
  literary, artistic, political, or scientific value" (<https://www.law.cornell.edu/supremecourt/text/413/15>).
- **Harmful to minors: *Ginsberg v. New York* (1968).** New York's law covered nudity only if it "predominantly appeals to the prurient, shameful
  or morbid interest of minors", is "patently offensive", and is "utterly without redeeming social importance for minors"
  (<https://www.law.cornell.edu/supremecourt/text/390/629>).
- **Nudity alone is not enough: *Erznoznik v. Jacksonville* (1975).** "Clearly all nudity cannot be deemed obscene even as to minors."
  (<https://www.law.cornell.edu/supremecourt/text/422/205>)
- **Washington State** uses the same idea: the "dominant theme" must appeal to a prurient interest in sex, and the work be "utterly without redeeming
  social value" (RCW 9.68.050, <https://app.leg.wa.gov/rcw/default.aspx?cite=9.68.050>).
- **Figures under 18 are another matter, and a crime at its worst.** US law covers the "lascivious exhibition" of a minor's body, computer pictures
  that look real included (18 U.S.C. 2256, <https://www.law.cornell.edu/uscode/text/18/2256>). A plain medical drawing is not that. **Our line
  should be far stricter than the law: no such figure, no such file, no such slider.**

So a plain anatomical figure of an adult falls under none of these, as long as it is a lesson and looks like one (a judgement).

## 2. The operator's question: is a click enough?

- **Where a law asks for a real check.** Texas's law of 2023 covers a commercial website, "more than one-third of which is sexual material harmful to
  minors". Such material must be made to "pander to the prurient interest" and lack "serious literary, artistic, political, or scientific value for
  minors" (House Bill 1181, <https://capitol.texas.gov/tlodocs/88R/billtext/html/HB01181F.htm>).
- **The Supreme Court upheld it** on 27 June 2025 (*Free Speech Coalition v. Paxton*, <https://www.law.cornell.edu/supremecourt/text/23-1122>). It
  counted "At least 21 other States" with similar laws, and said that Texas's "only covers explicit portrayals of nudity or sex acts that
  predominantly appeal to the prurient interest".
- **So for a schoolbook figure: no check by these laws, and no click either.** We read Texas's text, not the other states'.
- **What a real check would collect.** Texas demands "digital identification", "government-issued identification", or a check of a person's
  records, such as "mortgage, education, and employment". Whoever checks "may not retain" it, but must see it first. **That breaks our rule of
  holding nothing about people.** If something ever needs such a check, the answer is to leave it out.
- **Why not ask for the age anyway?**
  - It invites a lie, and protects nobody.
  - An answer can bring duties. In US child privacy law, a site that learns a child is under 13 has "actual knowledge"; the rule itself "does not
    require operators to ask the age of visitors" ([FTC](https://www.ftc.gov/business-guidance/resources/complying-coppa-frequently-asked-questions)).
  - California's law, in force since today: nobody may request an age signal from the system "if not required to do so"
    ([our finding, 1.6 and 3.2](2026-10-10-california-ab-1043-age-signals.md)). A lesson gives us no reason to. That law is about the system's
    signal; a question of our own is not what it forbids.

## 3. What a switch does to the app's rating

**What is locked counts too, even if nobody uses it.**

- **ESRB (US):** "Unplayable content (i.e., “locked out”), if it is pertinent to a rating, must also be disclosed."
  (<https://www.esrb.org/ratings/ratings-process/>)
- **A warning from 2006:** the makers of *Grand Theft Auto: San Andreas* settled with the FTC over unused, "potentially viewable" content on its
  discs, and its publisher named costs of $24.5 million
  (<https://www.ftc.gov/news-events/news/press-releases/2006/06/makers-grand-theft-auto-san-andreas-settle-ftc-charges>).
- **Apple:** "Don’t include any hidden, dormant, or undocumented features in your app" (<https://developer.apple.com/app-store/review/guidelines/>).

| Who rates | What they say about nudity | What it means for a lesson |
| --- | --- | --- |
| **PEGI** (Europe) | "Depictions of nudity in a non-sexual context do not require a specific age rating" ([labels](https://pegi.info/what-do-the-labels-mean)) | No higher age by itself |
| **ESRB** (US) | "Brief and/or mild depictions of nudity" is Partial Nudity; "Graphic or prolonged" is Nudity ([guide](https://www.esrb.org/ratings-guide/)) | A label, perhaps a higher age. No word on lessons |
| **IARC** (most app stores, one questionnaire) | Its general scale allows "Non-graphic nudity" at 12+; Korea's for all ages allows no nudity ([definitions](https://globalratings.com/ratings-definitions/)) | Differs by country |
| **Google Play** | An exemption "if the primary objective is educational, documentary, scientific, or artistic", and not gratuitous ([policy](https://support.google.com/googleplay/android-developer/answer/9878810)) | Possible. But our app's main purpose is wider than a lesson |
| **Apple** | "Infrequent sexual content or nudity" is 13+. "Graphic", which "may include" "uncensored or full-frontal nudity", "can’t be published on the App Store" ([ratings](https://developer.apple.com/help/app-store-connect/reference/age-ratings-values-and-definitions/)) | **The one real risk.** No exception for lessons found there. Ask Apple first, or leave it out |

**So (a judgement): keep the whole figure out of the app itself.** Make it a download of its own, "Anatomy lesson", chosen by the person. Then the
main app holds no switch and no locked content. A store version leaves it out, or the store is told.

## 4. GitHub and our public files

GitHub's rules (<https://docs.github.com/en/site-policy/acceptable-use-policies/github-sexually-obscene-content>): "We recognize that not all nudity or
content related to sexuality is obscene. We may allow visual and/or textual depictions in artistic, educational, historical or journalistic
contexts". It adds that "a disclaimer can help communicate the context of the project", and that GitHub may let people opt in before viewing.

So put a short text beside the files: what they are for, adults only, made from no real person. Our art is public domain (CC0), so anybody may change
the figure, also in ways we would not like. We cannot stop that. It is one more reason for no young figure at all.

## 5. Does an anatomy lesson need a gate?

**By the laws read here, no.** A kind notice is enough, mostly so that nobody is surprised in front of others. Muscles, organs and bones need none.

**When the app is offered to schools:**

- **US internet filters.** Schools with federal internet discounts must filter what is "harmful to minors". The definition again needs a "prurient
  interest", a "lewd exhibition" or sexual act, and no "serious literary, artistic, political, or scientific value as to minors" (47 U.S.C.
  254(h)(7)(G), <https://www.law.cornell.edu/uscode/text/47/254>). A lesson is not that. A school's filter may still block it.
- **Parents' say, an example: Washington.** Sexual health education means "recurring instruction in human development and reproduction". Schools must
  tell parents, and excuse a child on a written request (RCW 28A.300.475,
  <https://app.leg.wa.gov/rcw/default.aspx?cite=28A.300.475>). **So reproduction gets a chapter of its own that can stay closed.**
- **Other states differ,** and some are stricter about books and pictures in schools. Not read.
- **Best for schools (a judgement):** they get the app without the whole figure, and add the lesson themselves.

## How to build it, if the operator wants it (a judgement)

1. Begin with what nobody objects to: bones, muscles and organs, and a smooth skin without details.
2. The whole figure comes last, if a lesson needs it: two adults, a neutral stance, flat light, parts named, no zoom for its own sake.
3. It is a separate model with a fixed adult age. It shares no slider with the players' bodies.
4. Made from data or drawings, never a scan of a real person without their written yes.
5. The notice as above, the same for everybody, and a setting for parents and schools to keep it closed.

## Certain, and a judgement

- **Certain:** the quoted laws, rulings and rules.
- **Judgement:** that our figure would fall outside them. It depends on how it looks and where it stands, and a local court or a store's reviewer can
  see it differently.

## Still unknown

- How Apple treats a schoolbook figure in an app that is not a medical one. Only Apple can say.
- The laws of the other states, and of the UK and the EU on young people online: the UK pages refused, the EU's were not looked for.
- Valve's (Steam) view: its survey page says little about it.

*I am not a lawyer, and this is not legal advice.*
