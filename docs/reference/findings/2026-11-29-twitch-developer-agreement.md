# What accepting the Twitch Developer Services Agreement commits HumanityOS to

**Research date: 29 November 2026.** Every source below was read on that date. Each carries its
own published or last-modified date beside it. The agreement itself was last modified on
12/04/2024 (4 December 2024), the Twitch Terms of Service it pulls in on 08/12/2026 (12 August
2026), and Twitch's developer pages show no dates of their own. If you read this later, check the
agreement's "Last modified" line first: Twitch may change it at any time, and continuing to use
Twitch's materials counts as accepting the change (TA-13).

**I am not a lawyer. This is a reading of public sources, not legal advice.** Nobody qualified has
reviewed it. The agreement is a contract, and how a court or Twitch's own enforcement team would
read it is not something this document can promise.

It follows the same day's [`2026-11-29-stream-live-status.md`](2026-11-29-stream-live-status.md),
which covers how live status is checked and how the Twitch player is embedded (its TW-1 to TW-16);
this finding reads the agreement behind all of that, whole. The plan it serves is
[`docs/design/stream-live-status.md`](../../design/stream-live-status.md), decision 1 ("Register a
HumanityOS Twitch app"). Where to write to YouTube and Rumble is in the companion
[`2026-11-29-youtube-rumble-contacts.md`](2026-11-29-youtube-rumble-contacts.md).

## The question

If HumanityOS registers a Twitch application (a Public client with no secret, so each streamer's own
app can learn their live status over EventSub WebSocket) and embeds Twitch's player on in-game
screens, what does accepting Twitch's Developer Services Agreement commit the project, and the
person who accepts it, to?

## The short answer, in plain words

**Who signs.** A person signing as themselves, or a business through someone with authority to bind
it (TA-1). HumanityOS has no company, foundation or fiscal sponsor, so whoever registers signs **as
an individual, personally**, and must be of legal age (TA-1). A Twitch "organization" is a team
feature of the developer console meant for game studios and brands, not a legal entity, so it does
not change who is bound (TA-2).

**It already applies once Twitch's player is embedded.** The agreement covers Twitch's "embeddable
players", binds from the first use of any of its materials, and says a developer account may not be
needed (TA-3). So putting Twitch streams on in-game screens (rung 2) binds whoever distributes the
app to this agreement even if no Twitch app is ever registered. Registering the Public client for
rung 3 adds a Client ID and an account; it does not add a different contract.

**What it lets us do.** Use Twitch's APIs and embeds to build and run HumanityOS, free of charge, on
a licence Twitch can revoke at any time (TA-4). Show Twitch content, name Twitch as the source, and
embed Twitch's own player, which Twitch says it encourages (TA-18).

**What it asks of us.**
- Follow every guideline, policy and document Twitch publishes for developers, plus its Terms of
  Service, Community Guidelines and Trademark Guidelines (TA-5).
- Keep "Keys" secret and respect rate limits (TA-8, TA-9). Twitch's own pages say a Client ID is
  public and can be embedded in a web page's source; a secret is never exposed (TA-10).
- Reasonable security, and report any security incident to `legal@twitch.tv` (TA-11).
- Let Twitch audit and crawl the app (TA-11), and accept that Twitch may describe it publicly
  (TA-16).
- Publish a privacy policy, ask only for the permissions a feature needs, get consent, and disclose
  any tracking with an opt-out (TA-14).
- Use Twitch data only to improve the person's experience; delete it on termination or when the
  person or Twitch asks; keep displays linked back to Twitch (TA-12, TA-13).
- Give users support; Twitch may send users with questions to the registration email address (TA-11).

**What it forbids.**
- Keeping Twitch content or API data longer than a 24-hour cache, or passing it on: no sharing with
  third parties, and "Re-syndication and re-distribution" of API data is prohibited (TA-17). Twitch data may not
  be sold, licensed or "made available to, or otherwise shared with" third parties without Twitch's
  written permission (TA-12).
- Marketing, advertising profiles, demographic clusters or data brokers built on Twitch data (TA-15).
- Scraping twitch.tv (its Terms, carried in by TA-5; already TW-12 of the stream finding), using
  undocumented endpoints, reverse engineering (TA-6).
- Combining Twitch's materials with software under a licence that would force Twitch to disclose or
  license them, naming "open source software licenses" as the example (TA-7).
- Any player but Twitch's own; covering or obscuring the player, its adverts or the Twitch marks;
  embedding on sites that "target children under 13"; taking payment from a streamer to show their
  stream in a place they do not own; charging people specifically for the ability to watch (TA-18).
- "Twitch" in the app's name; altering Twitch's logos, colours included (TA-19).

**Ending it.** Twitch may end the agreement, revoke keys or cancel the account at any time, for any
reason or none, without notice, and the licence ends by itself on any breach. We may end it at any
time by stopping. Either way, Twitch data must then be deleted (TA-13, TA-4, TA-8).

**Liability.** Twitch gives no warranty and excludes its own liability for indirect and similar
damages. The signer **indemnifies Twitch, with no cap stated**, against third-party claims arising
from misuse, from a breach, or from "the performance, promotion, sale, or distribution of Your
Services", and Twitch may take over the defence (TA-20).

**Law and courts.** California law; the courts of San Francisco County, unless the signer's local
law requires local courts (TA-21). No assignment without Twitch's consent (TA-21).

**Red flags for a small open-source project with no legal entity** (each is under "What it means",
judgement calls):
1. The indemnity falls on one private person, uncapped, and covers claims arising from distributing
   HumanityOS itself (TA-20, TA-1).
2. Rung 3's automatic "I'm live" from Twitch's `stream.online`, carried to other people and other
   servers, may be the sharing of Twitch data that TA-12 and TA-17 forbid without written permission.
   Not settled; see unknown 1.
3. Twitch embeds may not appear on sites that "target children under 13" (TA-18), and HumanityOS has
   a family audience.
4. A Public client's ID is public by design, so anyone (a fork, or a bad actor) can use it, while the
   agreement makes the developer responsible for "All activities that occur using your Keys" (TA-8,
   TA-10; see "Where sources disagree").
5. The app's own Twitch icon is a recoloured outline of Twitch's Glitch logo, and the Trademark
   Guidelines forbid altering Twitch's logos (TA-19).

**No conflict found** with the open-source rule as long as Twitch's code is never copied into the
repository (calling the API and loading Twitch's iframe are not "combining" in that sense, TA-7), with
the privacy rules (the agreement requires a privacy policy, consent and deletion, and nothing in it
requires reporting who watches whom), or with a Public client (no secret exists to protect).

## How this was researched

Primary sources only: the agreement and the three documents it incorporates by name on Twitch's own
legal site, and the developer documentation on dev.twitch.tv. Before reading any page of a site, that
site's `/robots.txt` was read first, in its own step (results below). Pages were downloaded whole and
reduced to text, and every quotation below was checked by a script against the downloaded page, so
quotations are exact except that line breaks and runs of spaces are shown as one space. Quotations are
kept to the words that carry the meaning; the rest is described in plain words with the clause named.

The agreement at `https://legal.twitch.com/legal/developer-agreement/` was read in full: its body
(sections I to XIII) and Schedules 1 (the Twitch APIs and embeds), 2 (Extensions), 3 (Drops) and 4
(box art). Only Schedule 1 applies to what HumanityOS plans; the agreement says each Schedule applies
"only" to someone who engages in that activity (section I).

## robots.txt, as read on 29 November 2026

- **legal.twitch.com**: no `robots.txt` (HTTP 404), so no rules. The agreement, its archive list, the
  Terms of Service and the Trademark Guidelines were read there.
- **dev.twitch.tv**: `User-Agent: *`, `Allow: /`; disallows only `/user/*`, `/admin/*`, `/login`.
  Five documentation pages were read.
- **www.twitch.tv**: for `User-agent: *` disallows `/embed/`, `/popout/`, `/chat/`, `/stream`,
  `/search`, `/user/*` and others. Nothing was read there except `robots.txt`.
- **help.twitch.tv**: allows all. Not needed.
- **discuss.dev.twitch.com** (the developer forums): allows ordinary pages for `User-agent: *`,
  disallows `/search`, `/session`, `/admin/` and similar. Not read; named as a contact route only.
- **link.twitch.tv** (a Bitly short-link host): allows all. Not followed.
- **brand.twitch.com**: no `robots.txt` (HTTP 404). Its front page was fetched but is drawn by
  JavaScript, so no text could be read (see "Sources you could not reach").

---

## Findings

### Who signs, and when the agreement starts to bind

- **TA-1. An individual or a business can be the "Developer"; the signer must be of legal age.**
  https://legal.twitch.com/legal/developer-agreement/ ("Last modified on 12/04/2024"), opening
  paragraph: "This is an agreement between Twitch Interactive, Inc. and its affiliates (“Twitch”) and
  you (if registering as an individual) or the entity you represent (if registering as a business)
  (“Developer” or “you”)." Section XI.A: "You are at least the legal age of majority in the
  jurisdiction where you reside, and you are able to form a legally binding contract." and, for a
  business, the person accepting "represents that he or she has all necessary legal authority to bind
  Developer to this Agreement". Section IV.A asks for "true, accurate, current, and complete
  information about yourself and your business". The project's own pages state there is no entity to
  sign for it: `docs/outreach/for_funders_and_sponsors.md` ("no 501(c)(3), no foundation, and no
  fiscal sponsor at this time").
- **TA-2. Twitch "organizations" are a console feature for studios and brands, approved at Twitch's
  discretion.** https://dev.twitch.tv/docs/companies/ (no date shown): "We intend for organizations to
  be a tool for developers, game publishers and studios, or for brands that work with Twitch solutions
  or products." and "You must register an organization to manage games, even if you’re the only
  member." Registration asks for a legal-looking profile (organization URL, size, country, the
  creator's name and job title), "Processing typically takes two business weeks", and "We reserve the
  right to reject any organization request for any reason." Applications are registered from a
  person's own console: https://dev.twitch.tv/docs/authentication/register-app/ (no date shown): "Log
  in to the developer console using your Twitch account." and "You must also enable two-factor
  authentication (2FA) for your account."
- **TA-3. The agreement binds on first use of any Twitch material, embeddable players included, with
  or without a developer account.** Agreement, section I: "By accessing and using the Program
  Materials, you are entering into a legally binding agreement with Twitch". Section II.A.3: "access to
  and use of Program Materials may or may not require creation of a Twitch developer account".
  Schedule 1: "“Twitch APIs” means any of the Program Materials we make available to use Twitch’s
  application programming interfaces, embeddable players, and other materials". Section IX: "The term
  of this Agreement will commence on the earlier of your acceptance of these terms or your first use of
  any of the Program Materials".

### What the licence allows, and what comes with it

- **TA-4. A free, worldwide, revocable licence, only to build and run our own app, ending by itself on
  any breach.** Section II.B.2: Twitch grants a "limited, non-exclusive, worldwide, royalty-free,
  non-transferable, non-sublicensable, revocable license" to "Use and reproduce the Program Materials
  solely to develop, test, promote, measure, support, and operate Your Services." Section II.B.3: all
  licences "will immediately and automatically terminate if you do not comply with any term or
  condition of this Agreement, or for any reason or no reason at all, at any time." Twitch's marks may
  be used only "solely to attribute Twitch’s offerings as the source of the Program Materials"
  (II.B.2.ii).
- **TA-5. It pulls in every developer guideline Twitch publishes, plus its Terms of Service,
  Community Guidelines and Trademark Guidelines.** Section I: the agreement includes "all terms, rules,
  and policies that we make available for participating and using the Program Materials, including on
  the Twitch Developer Site". Section II.B.3: "You must comply with all instructions and requirements in
  any integration documents, guidelines, policies, terms, or other documentation that we provide or make
  available to you." Section II.B.4 names the Trademark Guidelines, the Terms of Service and the
  Community Guidelines, and adds: "Your Services will not, and you will not encourage or create
  functionality for your end users or other third parties that violates Twitch’s Terms of Service or
  Community Guidelines." Where they conflict, the agreement wins (II.B.4).
- **TA-6. No reverse engineering, no undocumented endpoints.** Section II.B.3: "You will not reverse
  engineer, disassemble, or decompile the Program Materials". Section XI.I: unless Twitch gives written
  permission, the developer "will only access Program Materials documented on the Twitch Developer
  Site." (Scraping twitch.tv is forbidden by the Terms of Service the agreement carries in; quoted as
  TW-12 in the stream finding.)
- **TA-7. The one clause about open-source licences: Twitch's materials must not be mixed into code
  whose licence would force Twitch to disclose or license them.** Section II.B.3: "You will not use the
  Program Materials with any software or other materials that are subject to licenses or restrictions
  (e.g., open source software licenses) that, when combined with the Program Materials, would require
  Twitch to disclose, license, distribute, or otherwise make all or any part of such Program Materials
  available to anyone." Section XI.H, the other way round: the developer will include "any
  attributions, copyright information, and other notices" that third-party "open source" software in
  the app requires. Nothing in the agreement forbids an app being open source, or publishing a Client
  ID.

### Keys, limits, security, audits and support

- **TA-8. Keys are the developer's responsibility; Twitch may revoke them or cancel the account at
  will.** Section IV.B defines Keys as "unique security keys, secrets, tokens, access codes,
  passwords, or other credentials (collectively, “Keys”)", then: "All activities that occur using your
  Keys are your responsibility. Keep them secret." They may not be sold, transferred or sub-licensed,
  and "Twitch maintains the right to revoke your Keys for any reason or no reason at all, at any
  time." Section IV.A: "Twitch maintains the right to cancel your developer account and any Twitch App
  IDs associated with your developer account for any reason or no reason at all, at any time."
- **TA-9. Rate limits.** Section IV.C: the developer will not "exceed or circumvent any limitations on
  the API calls you may make"; breaking this may lead to access being "temporarily suspended, limited,
  or permanently blocked." (The numbers are in the stream finding, TW-4.)
- **TA-10. Twitch's documentation: a Client ID is public; a secret is never exposed; each application
  its own Client ID; a desktop app on Windows should be a Public client.**
  https://dev.twitch.tv/docs/authentication/register-app/ (no date shown): "Client IDs are considered
  public and can be embedded in a web page’s source."; of a client secret, "You must keep it
  confidential and never expose it to users, even in an obscured form."; "Do not share client IDs among
  applications; each application must have its own client ID." and "Sharing client IDs among
  applications may result in the suspension of your application’s access to the Twitch API." The app's
  name "must be unique among all Twitch applications".
  https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/ (no date shown): "if your application
  is on a more open platform (such as windows) we suggest using public"; with the device code flow or
  PKCE without a backend "you will need to register your application as the Public type."; the client
  secret field: "Do not include this if your app’s Client Type is Public."
- **TA-11. Security, incident reports, audits, crawling and user support.** Section IV.D: the app
  "must meet or exceed industry standard security measures", and "You must promptly report any security
  deficiencies in, or intrusions to, Your Services that you discover or are reported to you (“Security
  Incident”) to Twitch in writing via email to legal@twitch.tv". Section IV.E: the developer agrees to
  give Twitch access "to verify your compliance with this Agreement", and "You agree that we may crawl
  or otherwise monitor Your Services related to your use of the Program Materials and you agree not to
  block, restrict, or otherwise interfere with such efforts by Twitch." Section V: "Twitch may redirect
  Customers and potential end users of Your Service who have inquiries, or who require support, to the
  email address contained in your Registration Data." Schedule 1's introduction: "you must be honest
  about your relationship with Twitch, ensure end users understand your identity and the purpose of
  Your Services, and make it easy for people to contact you and promptly respond to questions and
  requests."

### Data

- **TA-12. Twitch data: improve the person's experience, never sell or share it, delete it on
  request (a negative finding on sharing).** Section VI.A defines "Twitch Data" as data collected "from
  the Twitch API", "including any insights derived from that data". Section VI.B: "Twitch Data may not
  be used for purposes other than: (a) creating compelling benefits that improve the end user
  experience" (and administrative messages, opt-out promotions, transactions, or purposes the person
  allowed, those last only with Twitch's written permission). Section VI.C: Twitch Data "may not be
  sold, licensed, monetized, distributed for commercial purposes, made available to, or otherwise shared
  with, any affiliates or third parties for any purpose without Twitch’s prior written permission."
  Section VI.F: "You must delete all Twitch Data collected upon termination of this Agreement,
  revocation, or reduction in scope of end user authorization, or upon Twitch’s or the end user’s
  request". Section VI.E: an app may not keep linking a Twitch user ID to a person "if they
  un-authenticate from your App".
- **TA-13. Keep displays accurate and linked to the source; the agreement can change under you;
  either side may end it.** Section VII.B and C: Program Materials must be updated "frequently to return
  complete and accurate information", and "You must ensure that there is a clear path to the source from
  displays of Program Materials in Your Services." Section VIII: Twitch may change the agreement "at any
  time in our sole discretion", and "Your continued use of the Program Materials after changes to this
  Agreement take effect will constitute your acceptance of the changes." Section IX: "Twitch may
  immediately terminate or suspend this Agreement, any rights granted herein, and/or your license to the
  Program Materials, at its sole discretion at any time, for any reason or no reason at all, with or
  without advance notice."; "You may terminate this Agreement at any time by ceasing use of all Program
  Materials."; "Upon termination of this Agreement, all licenses granted herein immediately expire and
  you must cease use of all Program Materials and delete all Twitch Data."
- **TA-14. A public privacy policy, least permissions, consent, and disclosed tracking.** Schedule 1,
  A: "You must only request access to the data and publishing permissions necessary to implement Your
  Services’ current features or services."; "You must provide a publicly available and easily accessible
  privacy policy or notice"; "If you are tracking an end user’s activity or using other behavioral
  advertising techniques, you must disclose that you are doing so and provide an opt-out mechanism."
  Section XIII.B: where an app handles personal data, it must "(i) provide legally adequate privacy
  notices to such end user; (ii) obtain any necessary consent from the end user". (The project
  publishes one: https://united-humanity.us/privacy.)
- **TA-15. No marketing, advertising or data-broker use of Twitch data (a negative finding).**
  Schedule 1, B forbids, without a separate agreement, "Using data collected from the Twitch APIs to
  target end users with marketing material or commercial offers available off the Twitch Services.",
  creating demographic clusters, and "Transferring profile content or end user data to any advertising
  network, data broker, or other advertising or monetization-related service." "Research" projects
  "that examine trends over specific time periods" need a separate agreement and approval.
- **TA-16. Confidentiality and publicity.** Section X: anything Twitch marks or that should be treated
  as confidential stays confidential, and "You acknowledge that Twitch may make public statements
  describing Your Services along with its integration with Twitch."
- **TA-17. Storage: a 24-hour cache, not shared; no re-syndication (a negative finding).** Schedule 1,
  C: do not store Twitch Content or Program Materials unless you have written authorization, control the
  rights, or "cache such information for only a twenty-four hour time period without further sharing it
  with third parties."; "Re-syndication and re-distribution of Program Materials or data as available
  from a Twitch API is prohibited."; cached results must be updated to "honor changes made on or related
  to Program Materials and Twitch Content." End-user data collected through the APIs is deleted on
  termination, revocation or request, as in TA-12.

### Embedding the player, adverts and money

- **TA-18. Embedding: Twitch's player only, nothing covering it or its adverts, not for children under
  13, not paid for by streamers, and no fee for watching itself.** Schedule 1, D.1: "We encourage you
  to use Twitch’s embeddable products to showcase Twitch Content." but "you must obtain authorization
  from the applicable Twitch end users before using their channels’ content to market or promote a
  commercial product or service." Then: "You must adopt and integrate our embeddable player for all
  Twitch video content."; "Do not modify, replace, interfere with, limit, block, cover, or obscure: (a)
  the functionality of embeddable experiences, including advertisements within the player; or (b) the
  Twitch Marks."; Twitch "may disable autoplay when the embed is not relevant or related to the user
  experience, meaning the embed is hidden, obscured, or located at the bottom of a page". Prohibited:
  embeds on websites that "(b) attempt to replicate the Twitch experience without offering additional
  content or data of substantial value on the same page; or (c) target children under 13."; "You must
  not create or implement embeddable experiences in exchange for any compensation (monetary or
  non-monetary, directly or indirectly) from a content provider on a site or service that the content
  provider does not own or operate." Permitted: "You can charge end users for access to Your Services
  that include Twitch embeddable experiences, but cannot charge fees specifically for the ability to
  watch or access those experiences." Showing Twitch chat brings Schedule 1, D.2, including "You must
  only retain chat logs as long as necessary for the operation of Your Services or to improve Your
  Services". (The embed documentation's SSL, `parent` and 400 x 300 rules are TW-13 of the stream
  finding.)

### Branding

- **TA-19. Twitch's name and logos: refer to Twitch freely, but not in an app's name, and never
  altered; in-game uses need a separate agreement.** https://legal.twitch.com/legal/trademark/ ("Last
  modified on 07/11/2018"), incorporated by TA-5: "Do provide a reference to Twitch as the source
  whenever and wherever possible, or to make a point about compatibility (“Compatible with Twitch”)."
  but "Don’t incorporate Twitch’s Brand Assets, or variants, in domain names, social media accounts,
  corporate names, app names" and "Don’t modify or alter Twitch Brand Assets in any way, such as changing
  the color or design of our logos, app icons, or screen shots." Under "In-Game Items": "We’re happy to
  consider these arrangements, but they will need to be subject to a separate agreement." Questions:
  "If you have any questions regarding these guidelines, please contact brandquestions@twitch.tv".

### Warranties, liability, law

- **TA-20. Twitch warrants nothing and limits its own liability; the developer indemnifies Twitch,
  with no cap stated.** Section XIII.D: "THE PROGRAM MATERIALS ARE PROVIDED TO YOU “AS IS”". Section
  XIII.F: "IN NO EVENT WILL TWITCH BE LIABLE TO YOU OR ANY CUSTOMER FOR ANY INDIRECT, SPECIAL,
  INCIDENTAL, EXEMPLARY, PUNITIVE, OR CONSEQUENTIAL DAMAGES". Section XIII.E: "You will defend, hold
  harmless, and indemnify Twitch from any claims, demands, suits, or actions brought by a third party or
  government body", including costs and attorneys' fees, to the extent arising out of misuse, a breach,
  or "(iii) the performance, promotion, sale, or distribution of Your Services"; "If we reasonably
  determine that a Claim might adversely affect Twitch, we may take control of the defense at our
  expense". The developer also warrants, among other things, that "use of Your Services by Twitch and
  its end users will not violate the rights of any third party, or any applicable regulation or law"
  (XI.D), and that the app complies with import and export laws, "including those applicable to
  software that incorporates or makes use of information security technology, including but not limited
  to encryption technology" (XI.F). Section XIII.C forbids exporting the Program Materials "to any
  country or to any foreign national that is subject to existing or future restrictions under any U.S.
  law".
- **TA-21. California law, San Francisco courts, no assignment.** Section XIII.G.4: "This Agreement
  will be governed by and construed in accordance with the laws of the State of California"; "All claims
  arising out of or relating to this Agreement will be brought exclusively in the federal or state courts
  of San Francisco County, California, USA", "or, if required by applicable law, then by competent civil
  courts within your jurisdiction of residence". Section XIII.G.2: "You may not assign any rights or
  obligations granted hereunder, in whole or in part, whether voluntarily or by operation of law, except
  with Twitch’s prior written consent." (Section VI.G adds that an individual developer who later
  works for someone else needs Twitch's written permission before that employer may process the Twitch
  Data.) The Terms of Service carried in by TA-5
  (https://legal.twitch.com/legal/terms-of-service/, "Last modified on 08/12/2026") also need the
  account holder to be at least 13 ("You promise us that you are at least 13 years old (or the minimum
  age required where you live if it is older than 13)") and ask for notice before suing: "You promise to
  notify us 60 days before filing a lawsuit against us".
- **TA-22. Earlier versions are published.** https://legal.twitch.com/legal/developer-agreement/archive/
  (no date of its own) lists prior versions dated November 01, 2023; September 03, 2020; November 15,
  2019; July 19, 2018; May 25, 2018; and August 22, 2016. They were not compared clause by clause.

### Asking Twitch

- **TA-23. There is no developer-support email; questions go to public channels.**
  https://dev.twitch.tv/support/ (no date shown) lists the documentation, the Developer Forums ("Ask our
  community for help. Twitch staff assist here as well!"), the TwitchDev Discord server, a feedback
  site, and GitHub bug reports. The only email addresses in the documents read are `legal@twitch.tv`
  (security incidents, TA-11; misuse of the brand) and `brandquestions@twitch.tv` (TA-19).

## Where sources disagree

1. **Is a Client ID a "Key" the developer must keep secret?** The agreement defines Keys widely
   ("unique security keys, secrets, tokens, access codes, passwords, or other credentials") and says
   "Keep them secret." (TA-8). Twitch's own documentation says "Client IDs are considered public and can
   be embedded in a web page’s source." (TA-10), and a Public client, which Twitch recommends on
   Windows, has no secret at all. The documentation is the more specific statement and is itself made
   part of the agreement (TA-5), so publishing the Client ID is very unlikely to be a breach. What the
   two leave open is the other half of IV.B: whether "All activities that occur using your Keys are
   your responsibility" reaches activity by strangers who copy a public Client ID from the source.
   That is a judgement, and unknown 2.
2. **The stream finding's judgement on re-syndication, read against section VI.** The same day's stream
   finding judged that a streamer publishing their own status "sidesteps" Schedule 1, C's
   re-syndication clause. It did not quote section VI.C, which forbids Twitch Data, "including any
   insights derived from that data", being "made available to, or otherwise shared with, any affiliates
   or third parties" without written permission (TA-12). Read together, an app that turns "I'm live" on
   automatically from Twitch's `stream.online` and sends it to other people is closer to the line than
   that judgement suggested. A claim the streamer makes by hand (rung 1) is untouched, because no Twitch
   data is involved. See unknown 1.

## What is still unknown, and what would settle it

1. **May the streamer's own app, after Twitch's `stream.online` for their own channel, publish "I'm
   live" to other people and other servers, or is that Twitch Data shared with third parties (VI.C) or
   re-distributed (Schedule 1, C)?** The narrower reading: VI.C is about handing data sets to other
   businesses, the information is the streamer's own and public on Twitch, and the streamer chooses to
   publish it. The wider reading: the words cover "any affiliates or third parties for any purpose".
   **Settles it:** a written answer from Twitch. There is no developer legal address; the routes are a
   post on the Developer Forums, where Twitch staff answer (free, public, days to weeks), or a letter to
   `legal@twitch.tv` (free; that address is published for security incidents and brand misuse, so it
   may not be routed). A lawyer's reading is the other route.
2. **Does "All activities that occur using your Keys are your responsibility" make the signer answer
   for strangers who reuse the public Client ID?** **Settles it:** a lawyer's reading, or Twitch's
   answer to the same forum question. Practical mitigation regardless: the Client ID lives in a data
   file that a fork replaces with its own (TA-10 requires each application to have its own), and the
   key can be rotated if abused.
3. **Does HumanityOS "target children under 13" in Twitch's sense?** It is an all-ages platform with
   a family audience; the clause is about sites that target children. **Settles it:** a decision in the
   design (keep Twitch embeds out of any child-directed area or child account), and if the project ever
   targets children directly, Twitch's answer.
4. **How far does II.B.4 reach?** Its sentence begins "Your Services will not, and you will not
   encourage or create functionality" and ends "that violates Twitch’s Terms of Service or Community
   Guidelines". Literally it covers all of "Your Services", which section II.A.8 defines as the whole
   app. **Settles it:** a lawyer's reading; until then, the narrower reading
   (functionality that touches Twitch) is the working assumption, flagged as such.
5. **Do the export and encryption warranties (XI.F, XIII.C) raise anything for a downloadable,
   open-source app with post-quantum encryption, available worldwide?** Not researched here.
   **Settles it:** a dated finding on US export rules for publicly available encryption source code
   (the Export Administration Regulations), from primary sources.
6. **What changed between the 2023 version and the current one?** Not compared (TA-22). **Settles it:**
   reading the archived versions side by side (free, an hour).
7. **Does Twitch's newer brand page loosen the 2018 rule against altering logos?** brand.twitch.com
   could not be read as text. **Settles it:** a person opening https://brand.twitch.com/ in a browser,
   or asking `brandquestions@twitch.tv` whether a single-colour line icon of the Glitch, drawn in the
   app's theme colour beside a "Watch on Twitch" link, is acceptable (free).

## Sources you could not reach

- **https://brand.twitch.com/**: the page is drawn by JavaScript; a plain download returned no readable
  guidelines. Hoped for: current rules on using the Glitch logo in third-party apps, and whether a
  recoloured or outline version is allowed.
- **The archived agreement versions** (TA-22): listed, not read.
- **https://discuss.dev.twitch.com/**: allowed by its `robots.txt`, but not searched for staff answers
  on VI.C or on Client ID reuse; a person posting the question is the better route (unknown 1).
- **The Community Guidelines** (https://legal.twitch.com/legal/community-guidelines/): incorporated
  (TA-5), not read in full; nothing planned depends on their content beyond ordinary moderation.

## What it means for this project

### Certain (from the sources above)

- **Whoever accepts signs personally.** With no company or nonprofit, the agreement's "you" is the
  individual who registers, of legal age, with a two-factor Twitch account (TA-1, TA-2).
- **The agreement already governs embedding Twitch's player**, registered app or not (TA-3). Decision 1
  in the design is therefore a decision about rung 3 and about who holds the account, not about whether
  the project is under Twitch's agreement once rung 2 ships with Twitch on screen.
- **A Public client with its Client ID in the open code fits what Twitch's own pages describe**: a
  Public type for desktop apps on open platforms, and Client IDs that "can be embedded in a web page’s
  source" (TA-10).
  No secret exists, so IV.B's "Keep them secret." has nothing to bite on for that app.
- **Forks must register their own Client ID** ("each application must have its own client ID", TA-10).
- **Twitch's code must not be copied into the AGPL repository** in a way that would oblige Twitch to
  license it (TA-7); calling the API and loading Twitch's own player from Twitch at run time is not
  that.
- **Data rules**: improve the person's experience only; no selling or sharing; 24-hour cache with no
  sharing; delete on termination or request; least permissions; a public privacy policy; disclosed
  tracking with an opt-out (TA-12, TA-14, TA-15, TA-17). HumanityOS does no tracking, so the last has
  nothing to disclose.
- **Embedding rules**: Twitch's player only, unobscured, adverts and marks intact; not on child-directed
  pages; no payment from streamers to be featured on a screen they do not own; no fee charged
  specifically for watching (TA-18).
- **No "Twitch" in the app's name, and Twitch's logos unaltered** (TA-19).
- **Twitch can end it all at any time, without reason or notice** (TA-4, TA-8, TA-13), and the signer
  indemnifies Twitch without a stated cap (TA-20). California law and courts apply (TA-21).

### Judgement calls (the author's opinion; a reader may weigh the same sources differently)

- **The indemnity is the largest real cost, and it falls on one person.** Its third limb, "the
  performance, promotion, sale, or distribution of Your Services" (TA-20), is wide: a claim against
  HumanityOS for something unrelated to Twitch could, on a hostile reading, be pulled in. The
  probability is low for a free app that only reads live status and embeds Twitch's own player, but the
  exposure is personal and uncapped. Two ways to shrink it: register the Twitch app only when rung 3 is
  actually built (rung 2's embed binds the agreement anyway, but embedding alone uses no developer
  account, no data and no keys, which leaves far less to breach), and revisit the question if the project ever gains
  a legal entity or fiscal sponsor, which could then be the "business" that signs (TA-1).
- **Keep rung 3 the streamer's own claim, not Twitch's data passed on.** Until Twitch answers unknown 1,
  the cautious design is that the streamer's app, on Twitch's `stream.online`, offers the streamer a
  one-press "Tell people I'm live" (or a setting the streamer turns on once, in words that say the app
  will announce their own streams), and the badge keeps saying the person says they are live, not "Twitch
  says". No Twitch field (title, category, viewer count, thumbnail) is copied into the profile or sent to
  any server. That keeps what crosses servers to the person's own one-bit statement, which the design
  already signs as theirs.
- **Rung 4's server checks make each server operator a Twitch "Developer" in their own right**, under
  their own registered app (TA-10). The in-app Server Settings that take the Client ID and secret should
  say so in plain words, link the agreement, and keep the results on that server only (TA-17, the
  design's "never federate the answers").
- **Twitch on screens stays out of anything child-directed** (TA-18). HumanityOS is all-ages, not a
  children's service, so this is a design guard rather than a block: no Twitch embeds in any future
  child account or child-directed space.
- **Never feature streams for money.** A paid server tier (the 2026-11-22 paid-server finding) may
  include in-world screens that play Twitch, but must not charge for watching Twitch as such, and no
  streamer may pay to be shown on a public screen (TA-18). HumanityOS promotional material (the intro
  film, screenshots) must not show a streamer's channel without that streamer's permission (TA-18's
  marketing sentence).
- **Redraw the Twitch icon or ask.** The app draws a theme-coloured outline of the Glitch shape
  (`src/gui/widgets/icons.rs` `paint_twitch`, `web/shared/icons.js`), and the 2018 guidelines forbid
  "changing the color or design of our logos" (TA-19). Either use a neutral symbol (the generic play
  icon already used for Rumble and Kick) beside the word "Twitch", or ask `brandquestions@twitch.tv`
  (unknown 7). A Twitch logo drawn as an object inside the 3D world (a poster, a sign) needs a separate
  agreement (TA-19, "In-Game Items"); Twitch's own player on an in-world screen is the embed, not an
  in-game item.
- **Use a project address, not a personal one, as the registration email**, because Twitch may send
  users with questions there (TA-11), and keep the privacy policy's contact current.
- **Write the agreement's rules into the code's comments and the design doc where they bite**: the
  24-hour cache, the delete-on-unlink duty (VI.E, VI.F), least scopes (rung 3 needs no scope at all for
  `stream.online`, per TW-5), and the "Watch on Twitch" link as the "clear path to the source" (TA-13).
- **On the screen, say why Twitch might vanish.** Because Twitch can revoke the app at will (TA-8), the
  app should say in words, if Twitch stops answering for the HumanityOS app, that live status from
  Twitch is unavailable because Twitch withdrew access (a PLATFORM HOLDER'S RULE), and fall back to the
  person's own "I'm live".

**I am not a lawyer, and none of this is legal advice.** It is a dated reading of the agreement so that,
when the question comes back, a reader can see exactly what was read, when, and in which words. Before
anyone registers the app, re-read the agreement's "Last modified" date, and TA-12, TA-17, TA-18 and
TA-20 against the page on that day.
