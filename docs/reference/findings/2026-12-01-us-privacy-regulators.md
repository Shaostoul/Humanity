# Where a person in the United States may complain about a small, free HumanityOS server, and which US privacy laws reach it

**Research date: 1 December 2026 (Pacific).** Every quotation below was read that day from the
page named beside it, never from memory.

**This is not legal advice.** It is an AI's reading of US statutes and regulators' own pages,
written down with the words that carry the meaning so that a lawyer can check it quickly. Where a
conclusion is the project's own judgement, it is labelled as one.

Companion findings: [`2026-11-07-privacy-notice.md`](2026-11-07-privacy-notice.md) (the notice
itself, the COPPA Rule and the comprehensive state laws' thresholds, read on 7 November 2026, not
repeated here), [`2026-10-10-childrens-online-safety-rules.md`](2026-10-10-childrens-online-safety-rules.md)
(children's rules and the protected setup), and the 30 November 2026 findings for the Philippines
and Singapore, whose regulators are already in `data/server/regulators.json`.

**Method.** `curl -A "Claude-User (research tool)"`, each site's `robots.txt` read first in a step
of its own, tags stripped by script and every quotation checked by script against the downloaded
text (entities decoded, spaces collapsed). USA.gov's `robots.txt` asks a 10-second crawl delay;
its three pages were read in separate steps, more than 10 seconds apart.

## The question

When a person in the United States is unhappy with how a small, free, volunteer-run HumanityOS
chat server handles their personal data, which public bodies may they complain to, and which US
privacy laws (children, breaches, health data) could reach such a server?

## Short answer

- **The Federal Trade Commission** is the national door. Section 5 of the FTC Act declares
  "unfair or deceptive acts or practices in or affecting commerce" unlawful and directs the
  Commission to prevent "persons, partnerships, or corporations" from using them. Its definition
  of "corporation" counts only bodies "organized to carry on business for its own profit or that
  of its members", so a non-profit corporation is generally outside it; an individual is named
  ("persons"), so a volunteer acting alone is not excluded by the words. **Whether a free,
  donation-funded server is "in or affecting commerce" no source read today answers.** The US
  government's own guide sends people to the FTC at reportfraud.ftc.gov. People may report there
  whether or not the FTC can act.
- **Each state's attorney general** is the second door: the US government's guide calls each one
  "the top legal officer in your state or territory", and state privacy statutes read today are
  enforced through the state's consumer protection law (Florida and Nevada treat a violation as a
  deceptive trade practice; New York's attorney general may sue).
- **California's Privacy Protection Agency does not apply to such a server.** It enforces the
  CCPA, which "applies to for–profit businesses" meeting a revenue or volume threshold, and its FAQ
  says the CCPA "does not generally apply to nonprofit organizations". It takes complaints from
  anyone, but it has nothing to enforce against a free, volunteer-run server. **Not added** to the
  list of regulators.
- **Children (COPPA):** the duties (a notice, and "verifiable parental consent" before collecting
  a child's personal information) fall on an "operator", which the statute limits to a service
  "operated for commercial purposes" and which leaves out "any nonprofit entity that would
  otherwise be exempt from coverage under section 45". They attach to a service directed to
  children or one with "actual knowledge" that it is collecting from a child. The privacy page
  already says HumanityOS "is not meant for children under 13" and that an admin will erase what
  the server holds about a child.
- **A breach:** no single federal breach law covers this kind of data; each state has its own.
  Two examples read: New York reaches "Any person or business" and gives thirty days; Florida
  reaches a "commercial entity" and gives 30 days, and a breach of 500 or more Floridians also
  goes to the state's Department of Legal Affairs. Both are triggered by listed data (government
  ID numbers, financial account numbers, medical information, a user name or email with a
  password), not by every piece of personal data, and both leave out data that stays encrypted
  without its key. **A HumanityOS server, as built today, holds none of the listed items in plain
  form** (no passwords, no ID or account numbers, private messages sealed with keys it never has),
  with one exception to check: files people upload can contain anything.
- **Health data:** a few states have laws aimed at consumer health data; Nevada's is quoted as the
  example. Its definition includes "Bodily functions, vital signs or symptoms", and "collect"
  includes to "retain, receive". **No health data reaches a HumanityOS server today**
  (Body & Measurements is kept encrypted on the device; the website's private profile stays in the
  browser; vitals in the game are the game character's), so these laws do not reach the server as
  built. They would if a feature ever synced health details through a server.

## The findings

### 1. The FTC Act, Section 5 (15 U.S.C. 45) and its definitions (15 U.S.C. 44)

Sources: govinfo, "United States Code, 2024 Edition", Title 15, chapter 2, subchapter I,
<https://www.govinfo.gov/content/pkg/USCODE-2024-title15/html/USCODE-2024-title15-chap2-subchapI-sec45.htm>
and
<https://www.govinfo.gov/content/pkg/USCODE-2024-title15/html/USCODE-2024-title15-chap2-subchapI-sec44.htm>
(read 1 December 2026).

15 U.S.C. 45(a)(1):

> "Unfair methods of competition in or affecting commerce, and unfair or deceptive acts or
> practices in or affecting commerce, are hereby declared unlawful."

15 U.S.C. 45(a)(2), who the Commission may stop (the list of excepted banks, carriers and others is
left out here):

> "The Commission is hereby empowered and directed to prevent persons, partnerships, or
> corporations"

> "from using unfair methods of competition in or affecting commerce and unfair or deceptive acts
> or practices in or affecting commerce."

15 U.S.C. 44, "Corporation":

> "association, incorporated or unincorporated, which is organized to carry on business for its
> own profit or that of its members"

The definition says this twice, once for bodies with shares and once for those without, and both
times it requires that profit purpose. So a non-profit corporation or association is generally not
a "corporation" the FTC Act reaches. Nothing in Section 5 excludes a natural person ("persons"),
and nothing read today says whether running a free service is "in or affecting commerce".

### 2. Where the US government sends people to complain (USA.gov)

USA.gov is "the official guide to government information and services" of the U.S. General
Services Administration (its own footer). The FTC's own pages could not be read (see "Sources that
could not be reached"), so the complaint route is quoted from here.

<https://www.usa.gov/company-product-service-complaints> ("LAST UPDATED: July 2, 2026"):

> "Report scams and suspicious communications to the Federal Trade Commission."

The words "Federal Trade Commission" there link to `https://reportfraud.ftc.gov/?orgcode=USAGOV`.
The same page says:

> "File a complaint with your local consumer protection office"

<https://www.usa.gov/state-attorney-general> (no page date shown), a list linking every state's
and territory's attorney general:

> "Find your attorney general, the top legal officer in your state or territory."

### 3. California: the CCPA and the California Privacy Protection Agency

<https://cppa.ca.gov/webapplications/complaint> (the agency's complaint form; no page date):

> "If you believe your privacy rights have been violated, you can submit a complaint using this
> form."

> "The California Privacy Protection Agency (Agency) enforces the California Consumer Privacy Act
> (CCPA) and its implementing regulations."

> "The Agency does not represent individual consumers and cannot act as your attorney."

<https://cppa.ca.gov/faq.html> (no page date), "Who must comply with the CCPA?":

> "The CCPA applies to for–profit businesses that collect consumers' personal information (or have
> others collect personal information for them), determine why and how the information will be
> processed, do business in California, and meet any of the following thresholds:"

The thresholds that follow are a gross annual revenue of "$26.625 million or more", or to "Buy,
sell, or share the personal information of 100,000 or more California residents or households", or
half of revenue from selling or sharing. The same FAQ:

> "The CCPA does not generally apply to nonprofit organizations or government agencies."

The statute's own definition of "business" (Civil Code 1798.140(d)) was quoted in the 7 November
finding from the agency's compiled text and says the same.

### 4. Children: COPPA (15 U.S.C. 6501 and 6502)

Source: govinfo, "United States Code, 2024 Edition",
<https://www.govinfo.gov/content/pkg/USCODE-2024-title15/html/USCODE-2024-title15-chap91-sec6501.htm>
and
<https://www.govinfo.gov/content/pkg/USCODE-2024-title15/html/USCODE-2024-title15-chap91-sec6502.htm>
(read 1 December 2026).

6501(1):

> "The term "child" means an individual under the age of 13."

6501(2), "operator":

> "means any person who operates a website located on the Internet or an online service and who
> collects or maintains personal information from or about the users of or visitors to such
> website or online service, or on whose behalf such information is collected or maintained, where
> such website or online service is operated for commercial purposes"

> "does not include any nonprofit entity that would otherwise be exempt from coverage under section
> 45 of this title."

6502(b)(1)(A), what the FTC's rule must require:

> "require the operator of any website or online service directed to children that collects
> personal information from children or the operator of a website or online service that has
> actual knowledge that it is collecting personal information from a child— (i) to provide notice
> on the website of what information is collected from children by the operator, how the operator
> uses such information, and the operator's disclosure practices for such information; and (ii) to
> obtain verifiable parental consent for the collection, use, or disclosure of personal information
> from children;"

The rule itself (16 CFR Part 312), including the "commercial purposes" wording and an IP address
counting as personal information, was quoted in the 7 November finding; it was not re-read today
(see "Sources that could not be reached").

What the project's privacy page says, `docs/outreach/privacy_policy.md`, section "Children" (read
in the repository on 1 December 2026):

> "HumanityOS is for a general audience and is not meant for children under 13. If you are a parent
> and believe your child has used it, message an admin and we will erase what the server holds about
> them."

### 5. A breach: two state statutes as examples of the shape

There is no single federal breach-notification law for the data a chat server keeps; every state
has its own statute, with its own list of data that triggers it, its own deadline and its own
regulator. All fifty were not read. Two were chosen because their official text is clear and
readable by script, not for any connection to the project.

**New York, General Business Law 899-aa**, the Senate's official text,
<https://www.nysenate.gov/legislation/laws/GBS/899-AA> ("most recent revision (from 2025-03-28)"):

> "Any person or business which owns or licenses computerized data which includes private
> information shall disclose any breach of the security of the system following discovery or
> notification of the breach in the security of the system to any resident of New York state whose
> private information was, or is reasonably believed to have been, accessed or acquired by a person
> without valid authorization. The disclosure shall be made in the most expedient time possible and
> without unreasonable delay, provided that such notification shall be made within thirty days after
> the breach has been discovered, except for the legitimate needs of law enforcement"

"Private information" is a person's identifying information combined with listed data elements,
and only:

> "when either the data element or the combination of personal information plus the data element
> is not encrypted, or is encrypted with an encryption key that has also been accessed or acquired"

The listed elements are a social security number, a driver's licence or ID card number, financial
account and card numbers, biometric information, health insurance information, and:

> "(6) medical information, meaning any information regarding an individual's medical history,
> mental or physical condition, or medical treatment or diagnosis by a health care professional"

> "(ii) a user name or e-mail address in combination with a password or security question and
> answer that would permit access to an online account."

Who else is told, 899-aa(8)(a):

> "In the event that any New York residents are to be notified, the person or business shall notify
> the state attorney general, the department of state, the division of state police, and the
> department of financial services"

And who enforces it:

> "whenever the attorney general shall believe from evidence satisfactory to him or her that there
> is a violation of this article he or she may bring an action in the name and on behalf of the
> people of the state of New York"

**Florida, Statutes 501.171**, the Legislature's official text,
<https://www.leg.state.fl.us/statutes/index.cfm?App_mode=Display_Statute&URL=0500-0599/0501/Sections/0501.171.html>
("The 2026 Florida Statutes"; last amended "s. 9, ch. 2026-52"):

> "“Covered entity” means a sole proprietorship, partnership, corporation, trust, estate,
> cooperative, association, or other commercial entity that acquires, maintains, stores, or uses
> personal information."

> "A covered entity shall give notice to each individual in this state whose personal information
> was, or the covered entity reasonably believes to have been, accessed as a result of the breach."

> "but no later than 30 days after the determination of a breach or reason to believe a breach
> occurred"

> "A covered entity shall provide notice to the department of any breach of security affecting 500
> or more individuals in this state."

> "“Department” means the Department of Legal Affairs."

> "A violation of this section shall be treated as an unfair or deceptive trade practice in any
> action brought by the department under s. 501.207 against a covered entity or third-party agent."

The shape, from these two: a duty on whoever owns the data (New York: any person; Florida: a
commercial entity), triggered only by listed sensitive items that were not encrypted (or whose key
was taken too), a deadline of about thirty days, a notice to the state as well as to the people,
and enforcement by the attorney general's office as a consumer protection matter.

### 6. Health data: one state's consumer health data law (Nevada, NRS 603A.400 to 603A.550)

Source: the Nevada Legislature's official NRS chapter 603A,
<https://www.leg.state.nv.us/NRS/NRS-603A.html> ("[Rev. 4/15/2026 3:35:03 PM--2025]"; these
sections "Added to NRS by 2023"). A few other states have passed laws aimed at consumer health
data; Nevada's is quoted as one example of the shape, not a survey.

603A.430:

> ""Consumer health data" means personally identifiable information that is linked or reasonably
> capable of being linked to a consumer and that a regulated entity uses to identify the past,
> present or future health status of the consumer."

Among what the term includes:

> "(5) Bodily functions, vital signs or symptoms;"

603A.420:

> ""Collect" means to buy, rent, access, retain, receive, acquire, infer, derive or otherwise
> process consumer health data in any manner."

603A.465:

> ""Regulated entity" means any person who: 1. Conducts business in this State or produces or
> provides products or services that are targeted to consumers in this State; and 2. Alone or with
> other persons, determines the purpose and means of processing, sharing or selling consumer health
> data."

603A.550, enforcement: a violation "constitutes a deceptive trade practice" under the state's
deceptive trade practices chapter, and these sections "Do not create a private right of action".

### 7. What a HumanityOS server holds (from the repository, 1 December 2026)

Checked in the code, not from a design document:

- **Health details stay on the device.** The desktop's Body & Measurements and Private Notes are
  one encrypted file per identity in the app's own data folder (`src/gui/private_profile.rs`:
  "never sent anywhere"); the website's private profile (date of birth, allergies, medications) is
  kept in the browser under `humanity_profile_full_v1` (`web/pages/profile-app.js`), and the web
  chat copies only bio, pronouns, location, website and the two pictures between it and the server
  (`web/chat/chat-profile.js`, `PROFILE_PAGE_FIELDS`). Vitals and food in the game belong to the
  game character.
- **No password is held by any server**; identities are keys on the person's device (CLAUDE.md,
  "Identity"). Private messages and private files are sealed on the device before they leave it
  (the privacy notice's "How").
- **What the server does hold** (the privacy notice, `server_operator.item_what`): public keys,
  chosen names, profiles, room posts and shared files, sealed private messages, and internet
  addresses in the web server's log for about three days.

## What is still unknown, and what would settle it

1. **Does the FTC Act reach a free, volunteer-run server?** Whether a service given away free, with
   donations, is "in or affecting commerce", and whether a volunteer running it alone is reached as
   a "person" where a non-profit corporation would not be. Settled by a US lawyer's reading of the
   case law on Section 5 and non-profits; a short consultation.
2. **COPPA's "commercial purposes".** Whether donations, a fiscal sponsor, or a future paid feature
   would make a server "operated for commercial purposes". Same lawyer, same consultation.
3. **Uploaded files and breach laws.** A shared file or a bug-report screenshot could contain
   "medical information" or an ID number in plain form. Whether such user-uploaded content counts
   as "private information" the server "owns or licenses" under statutes like New York's is not
   answered by the text read. Settled by a lawyer.
4. **Which state laws reach an individual.** New York's breach law reaches "Any person"; Florida's
   only a "commercial entity". The other 48 states' statutes, and every state's general consumer
   protection law, were not read. Settled by a fifty-state breach chart from a law firm or a bar
   association, checked against each statute's official text.
5. **HIPAA and the FTC's Health Breach Notification Rule** were not researched. Both matter only if
   health data ever reaches a server; settled by reading 45 CFR Parts 160 and 164 and 16 CFR Part
   318 before any such feature is designed.
6. **Nevada's exemptions** (and other states' consumer health data laws) were not read; again they
   matter only if health data reaches a server.

## Sources that could not be reached

- <https://www.ftc.gov/> and <https://www.ftc.gov/robots.txt>: every request answered with a
  "Page Not Found" page (HTTP 404), the home page included, which reads as a refusal of automated
  reading; not worked around. Wanted the FTC's own description of what it does with a complaint and
  whether it reaches non-profits. (The 7 November finding met the same site answering 403,
  "resembles an abusive automated request".)
- <https://reportfraud.ftc.gov/>: its `robots.txt` reads "User-agent: *" then "Disallow: /", so no
  page was read. Wanted the complaint site's own words; USA.gov's link to it is quoted instead.
- The eCFR (16 CFR Part 312, the COPPA Rule): `www.ecfr.gov/robots.txt` now disallows
  `/api/versioner/v1/full/`, the path the 7 November finding used, so the rule was not re-read; the
  7 November quotations stand as of that date.

## What it means for this project

### Certain (the sources say so)

- Section 5 of the FTC Act names "persons, partnerships, or corporations", and its "corporation"
  requires a profit purpose for the body or its members.
- USA.gov sends complaints to the FTC at reportfraud.ftc.gov and lists every state's attorney
  general at usa.gov/state-attorney-general.
- The CCPA applies to for-profit businesses meeting a threshold; the CPPA says it "does not
  generally apply to nonprofit organizations".
- COPPA's "operator" requires "commercial purposes" and leaves out non-profits exempt from Section
  5; its duties attach to services directed to children or with actual knowledge of a child.
- The two breach statutes read trigger only on listed, unencrypted items, give thirty days, and
  involve the state attorney general's office.
- Nevada's consumer health data law counts receiving or keeping vital signs as collecting consumer
  health data.
- In the code today, no password, ID number, account number or health detail reaches a HumanityOS
  server, and private messages reach it sealed.

### Judgement calls (the project's own reading; a lawyer could disagree)

- **List the FTC and "State attorney general" as places to complain; do not list the CPPA.** People
  may report to the FTC and to their attorney general whatever the legal reach turns out to be, and
  both are the bodies the US government itself points to. The CPPA has nothing to enforce against a
  free, volunteer-run server, so listing it would mislead. (Done in `data/server/regulators.json`
  with this finding: `us-ftc` linking to reportfraud.ftc.gov, `us-state-ag` linking to USA.gov's
  list, with a note saying to pick the state you live in.)
- **COPPA probably does not bind a free, donation-funded server**, but the privacy page's under-13
  line and erase-on-request are the right posture either way; never direct a server at children
  without a lawyer's COPPA review.
- **The breach laws read probably do not trigger on what a server holds today**, because the items
  that trigger them are not there in plain form. Keep it that way: no passwords, no ID or account
  numbers, private messages sealed. Still keep a breach plan that meets the shortest deadline seen
  (thirty days) and tells the state attorney general, because uploaded files can hold anything.
- **Keep health data off servers.** The consumer health data laws are the strictest read today and
  reach anyone who merely receives or keeps such data. While Body & Measurements, allergies and
  medications stay on the device, they do not reach a server's owner.

### What the project should do

1. Ship the two US regulators (done with this finding).
2. Keep the rule that health details never reach a server; any feature that would sync them needs a
   consumer health data policy and a new finding first.
3. Keep passwords, ID numbers and account numbers off servers, and private messages sealed.
4. Write the server owner's breach plan to the thirty-day shape (people told, state attorney general
   told, a log of what was exposed).
5. Re-check the FTC and COPPA questions before any money flows through a server (donations through
   a server, paid features, a sponsor).

### Questions for a US lawyer

1. Is a free, donation-funded, volunteer-run chat server "in or affecting commerce" under 15 U.S.C.
   45, and can the FTC reach an individual volunteer running one where it could not reach a
   non-profit corporation?
2. Would donations, a fiscal sponsor or a paid feature make a server "operated for commercial
   purposes" under COPPA?
3. Do state breach statutes reach user-uploaded files (attachments, bug-report screenshots) that
   happen to contain medical information or an ID number?
4. Does a private message sealed on the person's device, with the key never on the server, fall
   under the statutes' encryption exception?
5. Do consumer health data laws reach an app's maker when the app keeps health details only on the
   person's own device and no server receives them?

**This is not legal advice.** It records what the sources read on 1 December 2026 said, so that a
lawyer, or a later session, can check it against the same words.
