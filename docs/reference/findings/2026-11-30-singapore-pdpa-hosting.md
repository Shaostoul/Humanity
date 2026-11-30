# A HumanityOS server rented in Singapore under Singapore's Personal Data Protection Act 2012

**Research date: 30 November 2026 (Pacific).** Every quotation below was read that day from the
page named beside it, never from memory.

**This is not legal advice.** It is an AI's reading of the Singapore regulator's published
guidance, written down with the words that carry the meaning so that a lawyer (ideally one admitted
in Singapore) can check it. The Act's own text could not be read today (below), so every statement
of the Act here is the Personal Data Protection Commission's statement of it.

Companion findings of the same day:
[`2026-11-30-philippines-data-privacy-act.md`](2026-11-30-philippines-data-privacy-act.md),
[`2026-11-30-philippines-cybercrime-act-preservation.md`](2026-11-30-philippines-cybercrime-act-preservation.md)
and
[`2026-11-30-philippines-registration-and-encryption.md`](2026-11-30-philippines-registration-and-encryption.md).

**Method.** `curl -A "Claude-User (research tool)"`, each site's `robots.txt` read first in a step
of its own, text extracted by script (`pdftotext` for the PDF) and every quotation checked against
it. The PDPC's `robots.txt` reads "User-Agent: *" then "Allow: /". Singapore Statutes Online
(sso.agc.gov.sg) refused even its `robots.txt` (a CloudFront "403 ERROR", "Request blocked.") and
was not read.

## The question

If a HumanityOS server for a Philippine village is a machine rented in Singapore, who carries the
duties of Singapore's Personal Data Protection Act 2012 (the hosting company, the project, a
volunteer), and what does the Act say about moving personal data out of Singapore?

## Short answer

- **The Act reaches the data while it is in Singapore, even though it was collected in the
  Philippines.** The regulator's own example is an overseas organisation that has a Singapore
  hosting company host its client database: the Act's data protection rules "apply in respect of
  the personal data in the client database when it is in Singapore".
- **The hosting company is a "data intermediary"** when it processes the data on the renter's
  behalf under a written contract. It then carries only three duties (protect the data, stop
  retaining it when it should, and tell the renter of a breach "without undue delay"). Everything
  else falls on the organisation it works for.
- **The organisation that rents and runs the server carries the full set of duties.** "Organisation"
  includes "any individual", wherever they live, so the project's maintainer, the project as a
  group, or a local volunteer can each be one. Two people are left out: an individual "acting in a
  personal or domestic capacity", and an employee acting for an organisation, and **the Act counts
  a volunteer as an employee**. So a volunteer who runs the server *for the project* is not
  personally the organisation; the project is, and stays responsible for what the volunteer does.
  A volunteer who runs it on their own account is the organisation.
- **The full set of duties** (ten, in the regulator's list): consent, purpose limitation,
  notification, access and correction, accuracy, protection, retention limitation, transfer
  limitation, data breach notification and accountability, which includes **designating at least
  one person responsible for compliance (a data protection officer) and publishing that person's
  business contact information**. Breach: assess quickly (generally within 30 days), and if it is
  notifiable, tell the Commission **within three calendar days**; a breach of 500 or more people
  is always notifiable to the Commission.
- **Moving data out of Singapore (the Transfer Limitation Obligation):** an organisation "must not
  transfer personal data to a country or territory outside Singapore except in accordance with the
  requirements prescribed under the PDPA", in essence by making sure the recipient is bound to
  "comparable" protection (by law, contract, binding corporate rules or a listed certification), or
  in listed cases such as the person's informed consent, data that is "publicly available in
  Singapore", or **data in transit** (passing through Singapore without being used there). For
  HumanityOS this touches **federation** (profiles replicated to servers elsewhere), **backups**
  pulled to a computer outside Singapore, and every message the server sends back to phones in the
  Philippines.

## The findings

Source for findings 1 to 6: the PDPC's "Advisory Guidelines on Key Concepts in the Personal Data
Protection Act", "Issued 23 September 2013" and "Revised 29 April 2026" (its cover page), linked as
"full document" from
https://www.pdpc.gov.sg/organisations/regulations-decisions/regulatory-guidance/advisory-guidelines-on-key-concepts-in-the-personal-data-protection-act
and served at https://www.pdpc.gov.sg/assets/34058be5-ae13-4c40-89e6-1c945d19f65c (PDF, read 30
November 2026). The landing page notes that "As of 29 April 2026, the section on "Conditions for
transfer of personal data overseas" has been updated to include references to the Global
Cross-Border Privacy Rules System, and the Global Privacy Recognition for Processors System."
Page numbers are the PDF's own.

### 1. Who is an "organisation", and who is left out (pages 22 to 24)

- The definition, as the guidelines quote it: "The PDPA defines an organisation as "any individual,
  company, association or body of persons, corporate or unincorporated whether or not formed or
  recognised under the law of Singapore; or resident, or having an office or a place of business,
  in Singapore"."
- "Every organisation is required to comply with the PDPA in respect of activities relating to the
  collection, use and disclosure of personal data in Singapore unless they fall within a category
  of organisations that is expressly excluded from the application of the PDPA."
- The exclusions: "a) Any individual acting in a personal or domestic capacity;" "b) Any employee
  acting in the course of his or her employment with an organisation; and" "c) Any public agency."
- What "domestic" means: "The term "domestic" is defined in the PDPA as "related to home or
  family"."
- Volunteers: "Employees are excluded from the application of the Data Protection Provisions. The
  PDPA defines an employee to include a volunteer. Hence, individuals who undertake work without an
  expectation of payment would fall within the exclusion for employees." And: "Notwithstanding this
  exclusion for employees, organisations remain primarily responsible for the actions of the
  employees (including volunteers) which result in a contravention of the Data Protection
  Provisions."

### 2. The hosting company as a data intermediary (pages 24 to 27)

- "The PDPA defines a data intermediary as "an organisation that processes personal data on behalf
  of another organisation but does not include an employee of that other organisation"."
- Its reduced duties: "a data intermediary that processes personal data on behalf of and for the
  purposes of another organisation pursuant to a contract which is evidenced or made in writing
  will only be subject to the Data Protection Provisions relating to (a) protection of personal data
  (later referred to as the "Protection Obligation"); (b) retention of personal data (later referred
  to as the "Retention Limitation Obligation"); and (c) notifying the organisation of data breaches
  as part of notification of data breaches (later referred to as the "Data Breach Notification
  Obligation"), and not any of the other Data Protection Provisions."
- "Processing" includes "b) holding;" and "f) transmission;" among seven listed operations.
- The organisation keeps the duties: "Section 4(3) provides that an organisation has the same
  obligations under the PDPA in respect of personal data processed on its behalf by a data
  intermediary as if the personal data were processed by the organisation itself."
- On breaches: "the data intermediary is required to notify the organisation without undue delay
  from the time it has credible grounds to believe that the data breach has occurred. The
  organisation remains liable for any breach of the Data Protection Provisions for any processing by
  a data intermediary on its behalf and for its purposes".

### 3. Data collected abroad and hosted in Singapore (pages 36 and 37)

- "The Data Protection Provisions apply to organisations carrying out activities involving personal
  data in Singapore. Where personal data is collected overseas and subsequently transferred into
  Singapore, the Data Protection Provisions will apply in respect of the activities involving the
  personal data in Singapore".
- The regulator's example, which is this project's case: "ABC, an organisation based overseas, has
  a contractual agreement with JKL, a data hosting company based in Singapore, for JKL to host ABC's
  client database. The Data Protection Provisions apply in respect of the personal data in the
  client database when it is in Singapore. Since JKL is acting as ABC's data intermediary in
  relation to the hosting of the client database pursuant to their contractual agreement, JKL is
  subject to the Protection, Retention Limitation and Data Breach Notification (in relation to
  notifying ABC of data breaches without undue delay) Obligations in respect of such hosting."
- Consent for data gathered abroad: "The Commission notes that where personal data is collected
  outside Singapore, such collection may be subject to the data protection laws of the country or
  territory in which it was collected (if any). In determining whether an organisation has complied
  with the Consent and Notification Obligations before collecting, using or disclosing the personal
  data in Singapore, the Commission will take into account the manner in which the personal data
  was collected in compliance with such data protection laws."

### 4. The ten obligations, in the regulator's one-line form (pages 34 and 35)

Five that matter most here, quoted:

- "f) The Protection Obligation (PDPA section 24): An organisation must protect personal data in
  its possession or under its control by making reasonable security arrangements to prevent (i)
  unauthorised access, collection, use, disclosure, copying, modification or disposal, or similar
  risks; and (ii) the loss of any storage medium or device on which personal data is stored."
- "g) The Retention Limitation Obligation (PDPA section 25): An organisation must cease to retain
  documents containing personal data, or remove the means by which the personal data can be
  associated with particular individuals as soon as it is reasonable to assume that (i) the purpose
  for which the personal data was collected is no longer being served by retention of the personal
  data; and (ii) retention is no longer necessary for legal or business purposes."
- "h) The Transfer Limitation Obligation (PDPA section 26): An organisation must not transfer
  personal data to a country or territory outside Singapore except in accordance with the
  requirements prescribed under the PDPA."
- "i) The Data Breach Notification Obligation (PDPA sections 26A to 26E): An organisation must
  assess whether a data breach is notifiable and notify the affected individuals and/or the
  Commission where it is assessed to be notifiable."
- "j) The Accountability Obligation (PDPA sections 11 and 12): An organisation must implement the
  necessary policies and procedures in order to meet its obligations under the PDPA and shall make
  information about its policies and procedures publicly available."

### 5. Moving data out of Singapore (Chapter 19, pages 122 to 129)

- 19.3: "section 26(1) provides that an organisation must not transfer any personal data to a
  country or territory outside Singapore except in accordance with requirements prescribed under the
  PDPA, i.e. to ensure that organisations provide a standard of protection to transferred personal
  data that is comparable to the protection under the PDPA."
- 19.4: "an organisation may transfer personal data overseas if it has taken appropriate steps to
  ensure that the overseas recipient is bound by legally enforceable obligations or specified
  certifications to provide the transferred personal data a standard of protection that is
  comparable to that under the PDPA."
- 19.5 lists the ways an obligation can bind the recipient: "a) any law;" "b) any contract that
  imposes a standard of protection that is comparable to that under the PDPA, and which specifies
  the countries and territories to which the personal data may be transferred under the contract;"
  binding corporate rules, or "d) any other legally binding instrument."
- 19.7, the other routes, which the regulator asks organisations to use "only if they are unable to
  rely on legally enforceable obligations or specified certifications": "a) the individual whose
  personal data is to be transferred gives his consent to the transfer of his personal data, after
  he has been informed about how his personal data will be protected in the destination country"
  (footnote 52 follows);
  "b) the individual is deemed to have consented to the disclosure by the transferring organisation
  of the individual's personal data where the transfer is reasonably necessary for the conclusion
  or performance of a contract between the organisation and the individual"; "c) the transfer is
  necessary for a use or disclosure that is in the vital interests of individuals or in the national
  interest"; "d) the personal data is data in transit; or" "e) the personal data is publicly
  available in Singapore."
- Footnote 52, on consent: "the organisation should (among other things) provide the individual
  with a reasonable summary in writing of the extent to which the personal data transferred to those
  countries and territories will be protected to a standard comparable to the protection under the
  PDPA."
- 19.11, data in transit: "Data in transit refers to personal data transferred through Singapore in
  the course of onward transportation to a country or territory outside Singapore, without the
  personal data being accessed or used by, or disclosed to, any organisation (other than the
  transferring organisation or an employee of the transferring organisation acting in the course of
  his employment with the transferring organisation) while the personal data is in Singapore, except
  for the purpose of such transportation. An example of data in transit would be data from overseas
  passing through servers within Singapore enroute to its destination overseas. An organisation
  transferring personal data overseas will be deemed to comply with the Transfer Limitation
  Obligation in respect of data in transit."
- 19.1, data the organisation keeps in its own hands abroad is not a "transfer" but stays fully
  covered: "In situations where personal data transferred or situated overseas remains in the
  possession or control of an organisation, the organisation has to comply with all the Data
  Protection Provisions." The examples include "an organisation stores personal data in an overseas
  data centre on servers that it owns and directly maintains."
- Page 26, when the host itself moves data abroad: "the organisation is responsible for complying
  with the Transfer Limitation Obligation in respect of any overseas transfer of personal data. This
  is regardless of whether the personal data is transferred by the organisation to an overseas data
  intermediary or transferred overseas by the data intermediary in Singapore as part of its
  processing on behalf and for the purposes of the organisation."

### 6. Breach notification and the data protection officer (Chapters 20 and 21)

- 20.4: "organisations should generally do so within 30 calendar days" (assess whether a breach is
  notifiable).
- 20.20: "Data breaches that meet the criteria of significant scale are those that involve the
  personal data of 500 or more individuals. Where a data breach affects 500 or more individuals,
  the organisation is required to notify the Commission, even if the data breach does not involve
  any prescribed personal data in paragraph 20.15."
- 20.22: "Upon determining that a data breach is notifiable, the organisation must notify:" "a) the
  Commission as soon as practicable, but in any case, no later than three (3) calendar days" and
  "b) where required, affected individuals as soon as practicable, at the same time or after
  notifying the Commission."
- 21.3: "Section 11(3) of the PDPA requires an organisation to designate one or more individuals to
  be responsible for ensuring that the organisation complies with the PDPA. This individual is
  typically referred to as a DPO." And: "legal responsibility for complying with the PDPA remains
  with the organisation and is not transferred to the designated individual(s)."
- 21.5: the designated individual should be skilled and empowered, "although they need not be an
  employee of the organisation."
- 21.6: "Section 11(5) of the PDPA requires an organisation to make available the business contact
  information of at least one individual designated by the organisation under section 11(3)".
  Footnote 85: "at least one of the business contact information of this designated individual
  should be a mailing address (e.g. the office address) or an electronic mailing address."

## What is still unknown, and what would settle it

1. **The Act's own words.** Singapore Statutes Online refused the request. The guidelines quote the
   definitions and paraphrase most sections; a lawyer should read sections 2, 4, 11, 24 to 26E and
   the Personal Data Protection Regulations 2021 (Part 3, transfers) on Singapore Statutes Online in
   a browser. Cost: free.
2. **Is a bare rented virtual machine "processing" by the host?** The guidelines' JKL example is a
   "data hosting company" hosting a database. A virtual private server provider never looks inside
   the machine, but "holding" is listed as processing. The safe reading is that the host is a data
   intermediary; a Singapore lawyer could confirm. Either way the renter carries the full duties.
3. **Are the phones in the Philippines "transfers" out of Singapore?** Every message the server
   delivers to a phone in the Philippines leaves Singapore. Whether delivering a person's own chat
   back to the people it was written for counts as a transfer, and whether "data in transit" covers
   a server that stores messages until the recipient comes online (sealed private messages are kept
   up to 30 days), are not answered by the guidelines read. A lawyer's question.
4. **Federation.** HumanityOS replicates signed profiles across federated servers. Profiles are
   public, so 19.7(e) ("publicly available in Singapore") may cover them; private data never leaves
   in the clear (private messages are sealed end to end). A lawyer should confirm the reading.
5. **Enforcement against someone abroad.** Whether the PDPC would or could act against an overseas
   individual who rents a Singapore server is outside what the guidelines say.
6. **Other Singapore laws** (online safety, content takedown, the Broadcasting Act's online codes)
   were not part of this research.

## Sources we could not reach

- https://sso.agc.gov.sg/robots.txt (and so all of Singapore Statutes Online): CloudFront "403
  ERROR", "Request blocked.", 30 November 2026. Wanted: the Personal Data Protection Act 2012 as
  in force, and the Personal Data Protection Regulations 2021.
- The PDPC's Key Concepts landing page renders its text with scripts; the PDF it links was read
  instead (above), which is the same document.

## What it means for this project

### Certain (from the regulator's own guidance)

- A server rented in Singapore puts the village's personal data under the PDPA while it is there,
  even though it was collected in the Philippines (the ABC and JKL example).
- The organisation that rents and runs the machine carries the full duties; the host carries three.
  An individual can be the organisation, wherever they live. A volunteer working for the project is
  not; the project is.
- Data protection officer: at least one named person, with business contact information made
  available, one of which should be a mailing address or an email address.
- A notifiable breach goes to the PDPC within three calendar days of deciding it is notifiable; 500
  or more people affected is always notifiable to the PDPC.
- Moving personal data out of Singapore needs comparable protection at the other end, or one of the
  listed routes.

### Judgement calls (an AI's reading, to be checked)

- **Who should be the organisation.** If the project's maintainer rents the Singapore machine, he
  is very probably the organisation under the PDPA and the controller under the Philippine Act at
  the same time. A local volunteer renting it on their own account would be the organisation
  instead (and certainly the controller under the Philippine Act). A Philippine server avoids the
  PDPA entirely and leaves one law (the Philippines') to follow. On this research alone, **a server
  in the Philippines run by a local, named, accountable person is the simplest legal arrangement**;
  Singapore adds a second regulator without removing the first.
- **Backups.** The current server's backups are pulled to the maintainer's computer in the United
  States. For a Singapore server that would be a transfer out of Singapore of everything the
  database holds (backups are sealed, but the organisation holds the key). Either keep that
  server's backups in Singapore, or rely on a 19.5 route; consent per 19.7(a) is weak for this.
- **The PDPA's duties are close to the Philippine Act's.** Meeting the Philippine Act (notice,
  accountable person, security, breach plan, little data kept) meets most of the PDPA too, except
  the three-day breach clock and the transfer rule, which are specific.

### What the project should do or check

1. Decide, before renting anything, **who the organisation is** for a Singapore server, and write
   it in that server's privacy page.
2. Name a **data protection officer** on that page with an email address (21.6, footnote 85).
3. Read the hosting company's terms to confirm they are a written contract under which it
   processes only for the renter (this is what makes it a data intermediary with three duties).
4. Add a **three-day PDPC clock** to the breach plan for a Singapore server, beside the Philippine
   Act's "promptly".
5. Keep a Singapore server's **backups in Singapore**, or settle with a lawyer which 19.5 route
   covers moving them.
6. Say in the privacy page which data leaves Singapore and where to (federated profiles, messages
   to phones in the Philippines, backups), with a short plain summary of how each is protected
   (footnote 52 asks for "a reasonable summary in writing").

## Questions for a lawyer

1. Is an individual in the United States who rents a virtual server in Singapore, and runs a free
   chat service on it for people in the Philippines, an "organisation" bound by the PDPA? Is the
   hosting company his data intermediary?
2. If a volunteer in the Philippines runs the same server for the project, is the volunteer
   excluded as an "employee" (a volunteer), leaving the project as the organisation?
3. Does delivering messages from the Singapore server to the people's own phones in the Philippines
   count as transferring personal data out of Singapore? Does "data in transit" cover messages held
   on the server for up to 30 days until the recipient connects?
4. Are public profiles replicated to federated servers abroad "publicly available in Singapore"
   for 19.7(e)?
5. Would the PDPC regard sealed (end-to-end encrypted) private messages, which the server cannot
   read, as personal data the organisation must protect, correct or give access to?

**Not legal advice, again.** These are the regulator's published guidance and an AI's reading of
it. Before a server for the village is rented in Singapore, a lawyer admitted in Singapore should
read this file and the Act itself.
