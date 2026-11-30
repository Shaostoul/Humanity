# A chat server for a Philippine village under the Data Privacy Act of 2012

**Research date: 30 November 2026 (Pacific).** Every quotation below was read that day from the
page named beside it, never from memory.

**This is not legal advice.** It is an AI's reading of the statute's own words, written down with
the words that carry the meaning so that a lawyer (ideally one admitted in the Philippines) can
check it. Where the text does not settle a question, this file says so and names what would.

Companion findings of the same day:
[`2026-11-30-singapore-pdpa-hosting.md`](2026-11-30-singapore-pdpa-hosting.md) (a server rented in
Singapore),
[`2026-11-30-philippines-cybercrime-act-preservation.md`](2026-11-30-philippines-cybercrime-act-preservation.md)
(what a "service provider" must keep) and
[`2026-11-30-philippines-registration-and-encryption.md`](2026-11-30-philippines-registration-and-encryption.md)
(registration of users, and encryption). It builds on
[`2026-11-07-privacy-notice.md`](2026-11-07-privacy-notice.md), the privacy notice finding for
united-humanity.us.

**Method.** Pages were read with `curl -A "Claude-User (research tool)"`, each site's `robots.txt`
read first in a step of its own, and the text extracted by script; every quotation was checked
against that text. The statute was read on lawphil.net (the Arellano Law Foundation's Lawphil
Project), which the brief for this research named as an acceptable source and whose `robots.txt`
returns "404 Not Found" (no rules). Lawphil's copy carries typing errors; where a quotation keeps
one, it is marked [sic]. The National Privacy Commission's own site and the Official Gazette both
answered with a robot check ("Just a moment... Enable JavaScript and cookies to continue") and were
**not read**: see "Sources we could not reach". So the Implementing Rules of 2016 and the
Commission's registration circular are NOT quoted here, and nothing below about them is a finding.

## The question

Would a volunteer-run HumanityOS chat server serving a village in the Philippines fall under the
Data Privacy Act of 2012, who would carry its duties, does the Act reach a server or operator
outside the Philippines, and what would it require in practice?

## Short answer

- **Whoever decides what the server collects and why is a "personal information controller".** The
  Act's definition turns on control ("controls the collection, holding, processing or use"), and
  leaves out anyone who only follows another's instructions (that person is a processor) and an
  individual acting for "personal, family or household affairs". A server run for a whole village
  is very probably not a household affair. A rented machine's hosting company, acting on the
  operator's instructions, is a processor.
- **Reach.** The Act covers anyone processing personal information in the Philippines, and
  controllers abroad who "use equipment that are located in the Philippines". So a server in the
  Philippines is covered whoever runs it, and a local volunteer is covered wherever the server is.
  For a server in Singapore run by the project from outside the Philippines, Section 6
  (extraterritorial application) applies when the processing is about Philippine citizens or
  residents and the operator has a "link with the Philippines"; whether a free service that people
  in a village choose to use is such a link is not settled by the text. **A lawyer's question; the
  safe plan is to act as if the Act applies.**
- **Registration.** The Act itself requires registration only of government contractors handling
  sensitive information of 1,000 or more people (Section 24). The general registration duty and
  its thresholds come from the Implementing Rules and the Commission's circular, which could not be
  read today. Unknown, and cheap to settle (below).
- **What the Act requires in practice:** a notice before collection telling people eight listed
  things (Section 16(b)), including the controller's identity and contact and the right to complain
  to the National Privacy Commission; a named accountable person (Section 21(b), the role commonly
  called a data protection officer; the rules' own term was not read); reasonable security (Section 20); **prompt** notice to the
  Commission and the people affected after certain breaches (Section 20(f); the Act says
  "promptly", the rules' deadline was not read); and the people's rights to be informed, to object,
  to access, to correct, to have data blocked or destroyed, to damages and to a copy in a usable
  format (Sections 16 and 18). Concealing a breach the Commission must be told of is a crime
  (Section 30).
- **Sensitive personal information** (religion, politics, health, age and more) may be processed
  only on one of the Act's listed grounds, consent first among them (Section 13). Public rooms will
  contain it, because people write about their lives.

## The findings

All from Republic Act No. 10173, the Data Privacy Act of 2012, approved 15 August 2012, read on
https://lawphil.net/statutes/repacts/ra2012/ra_10173_2012.html (page last modified 22 November
2021 by its server's header; read 30 November 2026).

### 1. Who is a controller, who is a processor

- Section 3(h): "Personal information controller refers to a person or organization who controls
  the collection, holding, processing or use of personal information, including a person or
  organization who instructs another person or organization to collect, hold, process, use,
  transfer or disclose personal information on his or her behalf. The term excludes:"
  "(1) A person or organization who performs such functions as instructed by another person or
  organization; and" "(2) An individual who collects, holds, processes or uses personal information
  in connection with the individual's personal, family or household affairs."
- Section 3(i): "Personal information processor refers to any natural or juridical person qualified
  to act as such under this Act to whom a personal information controller may outsource the
  processing of personal data pertaining to a data subject."
- Section 14 (the processor's own duty): "The personal information processor shall comply with all
  the requirements of this Act and other applicable laws."
- Section 3(g), what counts: "Personal information refers to any information whether recorded in a
  material form or not, from which the identity of an individual is apparent or can be reasonably
  and directly ascertained by the entity holding the information, or when put together with other
  information would directly and certainly identify an individual."
- Section 3(j), what processing is: "any operation or any set of operations performed upon personal
  information including, but not limited to, the collection, recording, organization, storage,
  updating or modification, retrieval, consultation, use, consolidation, blocking, erasure or
  destruction of data."
- Section 3(l), sensitive personal information, includes information "(1) About an individual's
  race, ethnic origin, marital status, age, color, and religious, philosophical or political
  affiliations;" and "(2) About an individual's health, education, genetic or sexual life of a
  person," (the list continues with offences and government-issued identifiers).

### 2. Where the Act reaches

- Section 4, scope: "This Act applies to the processing of all types of personal information and
  to any natural and juridical person involved in personal information processing including those
  personal information controllers and processors who, although not found or established in the
  Philippines, use equipment that are located in the Philippines, or those who maintain an office,
  branch or agency in the Philippines".
- Section 4 also leaves some things out; the one that touches this project: "(d) Personal
  information processed for journalistic, artistic, literary or research purposes;".
- Section 6, extraterritorial application, in full as lawphil gives it: "This Act applies to an act
  done or practice engaged in and outside of the Philippines by an entity if:" "(a) The act,
  practice or processing relates to personal information about a Philippine citizen or a
  resident;" "(b) The entity has a link with the Philippines, and the entity is processing personal
  information in the Philippines or even if the processing is outside the Philippines as long as it
  is about Philippine citizens or residents such as, but not limited to, the following:" "(1) A
  contract is entered in the Philippines;" "(2) A juridical entity unincorporated in the
  Philippines but has central management and control in the country; and" "(3) An entity that has
  a branch, agency, office or subsidiary in the Philippines and the parent or affiliate of the
  Philippine entity has access to personal information; and" "(c) The entity has other links in
  the Philippines such as, but not limited to:" "(1) The entity carries on business in the
  Philippines; and" "(2) The personal information was collected or held by an entity in the
  Philippines."

Note on reading Section 6: (a), (b) and (c) are joined by "and", which could mean all three must
hold, and (b) and (c) each say "such as, but not limited to", so the lists of links are examples.
The text does not say whether accepting a free service's terms on a phone in the Philippines is "a
contract ... entered in the Philippines". This is the central open question for a server in
Singapore run from outside the Philippines.

### 3. The principles and the grounds for processing

- Section 11: "The processing of personal information shall be allowed, subject to compliance with
  the requirements of this Act and other laws allowing disclosure of information to the public and
  adherence to the principles of transparency, legitimate purpose and proportionality." Personal
  information must be, among other things, "(d) Adequate and not excessive in relation to the
  purposes for which they are collected and processed;" and "(e) Retained only for as long as
  necessary for the fulfillment of the purposes for which the data was obtained or for the
  establishment, exercise or defense of legal claims, or for legitimate business purposes, or as
  provided by law;".
- Section 12 permits processing "only if not otherwise prohibited by law, and when at least one of
  the following conditions exists:" including "(a) The data subject has given his or her consent;"
  "(b) The processing of personal information is necessary and is related to the fulfillment of a
  contract with the data subject" and "(f) The processing is necessary for the purposes of the
  legitimate interests pursued by the personal information controller or by a third party or
  parties to whom the data is disclosed, except where such interests are overridden by fundamental
  rights and freedoms of the data subject which require protection under the Philippine
  Constitution."
- Section 3(b), consent: "any freely given, specific, informed indication of will, whereby the data
  subject agrees to the collection and processing of personal information about and/or relating to
  him or her. Consent shall be evidenced by written, electronic or recorded means."
- Section 13, sensitive information: "The processing of sensitive personal information and
  privileged information shall be prohibited, except in the following cases:" first among them
  "(a) The data subject has given his or her consent, specific to the purpose prior to the
  processing".

### 4. What people must be told, and their rights

- Section 16: the data subject is entitled to "(a) Be informed whether personal information
  pertaining to him or her shall be, are being or have been processed;" and "(b) Be furnished the
  information indicated hereunder before the entry of his or her personal information into the
  processing system of the personal information controller, or at the next practical opportunity:"
  "(1) Description of the personal information to be entered into the system;" "(2) Purposes for
  which they are being or are to be processed;" "(3) Scope and method of the personal information
  processing;" "(4) The recipients or classes of recipients to whom they are or may be disclosed;"
  "(5) Methods utilized for automated access, if the same is allowed by the data subject, and the
  extent to which such access is authorized;" "(6) The identity and contact details of the personal
  information controller or its representative;" "(7) The period for which the information will be
  stored; and" "(8) The existence of their rights, i.e., to access, correction, as well as the right
  to lodge a complaint before the Commission."
- The rest of Section 16: reasonable access on demand to "(1) Contents of his or her personal
  information that were processed;" and seven other items; to "(d) Dispute the inaccuracy or error
  in the personal information and have the personal information controller correct it
  immediately"; to "(e) Suspend, withdraw or order the blocking, removal or destruction of his or
  her personal information from the personal information controller's filing system upon discovery
  and substantial proof that the personal information are incomplete, outdated, false, unlawfully
  obtained, used for unauthorized purposes or are no longer necessary for the purposes for which
  they were collected."; and "(f) Be indemnified for any damages sustained".
- Section 18, portability: "The data subject shall have the right, where personal information is
  processed by electronic means and in a structured and commonly used format, to obtain from the
  personal information controller a copy of data undergoing processing in an electronic or
  structured format, which is commonly used and allows for further use by the data subject."

### 5. Security, breaches and the accountable person

- Section 20(a): "The personal information controller must implement reasonable and appropriate
  organizational, physical and technical measures intended for the protection of personal
  information against any accidental or unlawful destruction, alteration and disclosure, as well as
  against any other unlawful processing."
- Section 20(c) weighs "the nature of the personal information to be protected, the risks
  represented by the processing, the size of the organization and complexity of its operations,
  current data privacy best practices and the cost of security implementation." (so a small
  volunteer server is judged as a small volunteer server).
- Section 20(f), breach notice: "The personal information controller shall promptly notify the
  Commission and affected data subjects when sensitive personal information or other information
  that may, under the circumstances, be used to enable identity fraud are reasonably believed to
  have been acquired by an unauthorized person, and the personal information controller or the
  Commission believes (bat [sic: "that"] such unauthorized acquisition is likely to give rise to a
  real risk of serious harm to any affected data subject. The notification shall at least describe
  the nature of the breach, the sensitive personal information possibly involved, and the measures
  taken by the entity to address the breach."
- Section 21(b): "The personal information controller shall designate an individual or individuals
  who are accountable for the organization's compliance with this Act. The identity of the
  individual(s) so designated shall be made known to any data subject upon request."
- Section 21(a), when someone else processes for the controller: "The personal information
  controller is accountable for complying with the requirements of this Act and shall use
  contractual or other reasonable means to provide a comparable level of protection while the
  information are being processed by a third party."

### 6. Registration, in the Act's own text

The word "register" appears once in the Act (a search of the whole text), in Section 24: "In
entering into any contract that may involve accessing or requiring sensitive personal information
from one thousand (1,000) or more individuals, an agency shall require a contractor and its
employees to register their personal information processing system with the Commission". That is
about government contractors. Section 39 hands the details to rules: "Within ninety (90) days from
the effectivity of this Act, the Commission shall promulgate the rules and regulations to
effectively implement the provisions of this Act."

### 7. Penalties that bear on a small operator

- Section 25(a), unauthorized processing: "imprisonment ranging from one (1) year to three (3)
  years and a fine of not less than Five hundred thousand pesos (Php500,000.00) but not more than
  Two million pesos (Php2,000,000.00) shall be imposed on persons who process personal information
  without the consent of the data subject, or without being authorized under this Act or any
  existing law."
- Section 30, concealment: the penalty falls on "persons who, after having knowledge of a security
  breach and of the obligation to notify the Commission pursuant to Section 20(f), intentionally or
  by omission conceals the fact of such security breach."
- Section 35: "The maximum penalty in the scale of penalties respectively provided for the
  preceding offenses shall be imposed when the personal information of at least one hundred (100)
  persons is harmed, affected or involved as the result of the above mentioned actions."

## What is still unknown, and what would settle it

1. **The Implementing Rules (2016): the data protection officer's duties, the breach notice
   deadline, and what a privacy notice must hold beyond Section 16.** Not read (site refused). We
   expected, and could not confirm, a fixed number of hours for notifying the Commission after a
   breach; that number must not be used until someone reads it. Settled by a person opening the
   Commission's site (privacy.gov.ph) in an ordinary browser and copying the sections on the data
   protection officer and on breach notification, with the page's date. Cost: free, under an hour.
2. **Registration.** Whether a volunteer chat server for one village must register its processing
   system or its data protection officer with the Commission. The current circular on
   registration was not read; we believe it is NPC Circular No. 2022-04 (December 2022), which
   would have replaced NPC Circular No. 17-01, but that belief is unverified. (The Act's own word,
   in Section 24, is "personal information processing system".) Settled by the same
   browser visit: read the circular's list of who must register (headcount, number of people whose
   data is processed, and any sector list) and check whether "communications" or "social media"
   services are named regardless of size.
3. **Whether Section 6 reaches the project for a server in Singapore** that the project runs from
   outside the Philippines with no office, contract signed there or business there. Settled only by
   a Philippine lawyer's opinion, or by the Commission's own advisory opinions if one addresses a
   foreign free service (they are published on its site, which could not be read).
4. **Who is the controller of a federated server.** HumanityOS replicates signed profiles to other
   servers. Whether each server's operator is a separate controller of the copies it holds, or a
   joint controller with the origin server, is not addressed by the Act. A lawyer's question.
5. **Whether a public key alone is "personal information".** The definition looks to identity being
   ascertainable "by the entity holding the information" or "when put together with other
   information". A server with no sign-up holds keys, chosen names, public posts and (briefly) IP
   addresses; together they very probably identify people in a small village. A lawyer should
   confirm.

## Sources we could not reach

- https://privacy.gov.ph/robots.txt and the whole National Privacy Commission site (also the
  `www.` host): a robot check page, 30 November 2026. Wanted: the Implementing Rules and
  Regulations of 2016, the current registration circular, the breach management circular, the
  Commission's advisory opinions, and its page on how to file a complaint.
- https://www.officialgazette.gov.ph/robots.txt and the whole Official Gazette: a robot check page.
  Wanted: the official text of the Act and of the Implementing Rules.
- The UP Law Center's Office of the National Administrative Register
  (https://law.upd.edu.ph/onar/, read; robots `404`, no rules) holds filed agency rules, but its
  pages list issuances by bulletin rather than giving their text; the Implementing Rules were not
  found there.
- Lawphil has the Act but neither the Implementing Rules nor the Commission's circulars (its
  administrative issuances cover a few other agencies only).

## What it means for this project

### Certain (from the Act's words)

- Every HumanityOS server that serves the village has a controller under the Act, and that
  controller owes the people the Section 16(b) notice, the Section 16 and 18 rights, Section 20
  security, prompt breach notice under Section 20(f), and a named accountable person under Section
  21(b), at least whenever the Act applies (always for a server in the Philippines or a controller
  in the Philippines).
- A hosting company that rents out the machine and follows the operator's instructions is a
  processor; the controller "shall use contractual or other reasonable means to provide a
  comparable level of protection" (Section 21(a)). The host's standard terms may be that contract; someone must read
  them.
- The Act's own text sets no registration duty for a private, non-government server. Any duty comes
  from the rules, which were not read.
- The notice must say people may complain to the National Privacy Commission (Section 16(b)(8)).
  The current united-humanity.us privacy page names only the EU and UK regulators.

### Judgement calls (an AI's reading, to be checked)

- **Treat the Act as applying in every arrangement**, including a Singapore server run by the
  project. The duties it imposes are ones the project already mostly meets (a plain privacy page,
  erasure, little data kept, sealed private messages), so the cost of complying is small and the
  cost of being wrong about Section 6 is a criminal statute.
- **The cleanest arrangement is a local controller**: a named person or group in the village (or a
  registered local association) who is the controller for that server, with the project as
  supplier of the free software and, if it runs the machine, as a processor under a short written
  agreement. That puts the accountable person where the people are and where the Commission can
  reach them. A lawyer should say whether a volunteer can safely take this on.
- **Sensitive information in public rooms.** The server can read public rooms, and villagers will
  write about health, religion and politics there. Consent "specific to the purpose prior to the
  processing" (Section 13(a)) suggests a plain line where a person first posts to a public room:
  everyone in this room and the server's operator can read what you write here; private messages
  are sealed. The app's existing room notices may already do this; check.

### What the project should do or check

1. **A privacy page for each server that serves the village**, in plain English (Filipino later, by
   key), covering the eight Section 16(b) items in order: what is kept, why, how, who receives it
   (including other federated servers), automated access, **who the controller is and how to
   contact them**, how long each thing is kept, and the rights, **naming the National Privacy
   Commission** as where to complain. The existing `data/library/privacy_policy.md` is a good base;
   it is written for united-humanity.us and names its operator, so a village server needs its own
   copy naming its own operator.
2. **Name the accountable person** (Section 21(b)) for that server on the privacy page, with a way
   to reach them that does not require a HumanityOS account (an email address or phone number), and
   call them the data protection officer if the rules use that name.
3. **A written breach plan** for that server: how the operator learns of a breach, how they decide
   whether Section 20(f) applies, and how they notify the Commission and the people "promptly" (and
   within the rules' deadline once someone reads it). Concealing one is a crime (Section 30).
4. **Read the registration circular** (a person with a browser, one visit) and record the answer as
   a dated note added to this folder.
5. **Check the rights against the app:** access and a copy (Sections 16(c) and 18: is there an
   export of what the server holds about me?), correction, and erasure (the app has erase-account;
   confirm it reaches every copy the server holds, backups included, within the time the page
   promises).
6. **Keep collecting as little as now** (Section 11(d) and (e)): no sign-up, no phone numbers, no
   email, short logs. This is the strongest protection the project has under this Act. But read the
   Cybercrime Act finding first: it may require some logs to be kept longer.

## Questions for a lawyer

1. For a HumanityOS server in Singapore, run by the project's maintainer (a private person in the
   United States) with no presence, contract or business in the Philippines, used free of charge by
   people in a Philippine village: does Section 6 make the Data Privacy Act apply to him? Is
   accepting the app's terms on a phone in the Philippines "a contract ... entered in the
   Philippines"?
2. If a villager volunteers to run the server (in Singapore or the Philippines), is that person the
   personal information controller? Can a volunteer be shielded (an association, an agreement with
   the project, insurance), and what is the realistic exposure under Sections 25 to 35?
3. Must such a server register with the National Privacy Commission under the current circular, or
   register a data protection officer, at a few hundred users?
4. Is a public signing key, with a chosen display name and no other details, "personal information"
   under Section 3(g) in the hands of a server operator?
5. Does consent given by posting in a public room, after a plain notice, satisfy Section 13(a) for
   sensitive information people choose to write there?
6. With profiles replicated to federated servers abroad, who is the controller of each copy, and
   does the origin server's controller owe Section 21 accountability for the copies?

**Not legal advice, again.** This file records what the statute says and what we could not read.
Before the project or a volunteer runs a server for the village, a lawyer admitted in the
Philippines should read it, and someone should read the Implementing Rules and the registration
circular on the National Privacy Commission's own site.
