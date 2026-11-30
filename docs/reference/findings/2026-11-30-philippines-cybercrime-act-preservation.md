# What a "service provider" must keep under the Philippines' Cybercrime Prevention Act, and what the Supreme Court struck down

**Research date: 30 November 2026 (Pacific).** Every quotation below was read that day from the
page named beside it, never from memory.

**This is not legal advice.** It is an AI's reading of a statute and two Supreme Court rulings,
written down with the words that carry the meaning so that a lawyer (ideally one admitted in the
Philippines) can check it.

Companion findings of the same day:
[`2026-11-30-philippines-data-privacy-act.md`](2026-11-30-philippines-data-privacy-act.md),
[`2026-11-30-singapore-pdpa-hosting.md`](2026-11-30-singapore-pdpa-hosting.md) and
[`2026-11-30-philippines-registration-and-encryption.md`](2026-11-30-philippines-registration-and-encryption.md).
It sits beside the United States report-duty findings,
[`2026-10-10-report-duties-child-abuse-material.md`](2026-10-10-report-duties-child-abuse-material.md)
and [`2026-11-20-csam-reporting.md`](2026-11-20-csam-reporting.md).

**Method.** `curl -A "Claude-User (research tool)"`, `robots.txt` read first in a step of its own,
text extracted by script and every quotation checked against it. All texts were read on
lawphil.net, which the brief for this research named as an acceptable source (its `robots.txt`
returns "404 Not Found", so no rules). The Supreme Court's own sites (sc.judiciary.gov.ph and the
e-library) refused even their `robots.txt` and were not read; nor were the Official Gazette and the
Cybercrime Investigation and Coordinating Center (robot checks). Lawphil's copies carry occasional
typing errors; none falls inside a quotation below.

## The question

Under Republic Act No. 10175 (the Cybercrime Prevention Act of 2012), what must a "service
provider" keep and for how long, would a HumanityOS server serving a Philippine village be one, and
what did the Supreme Court strike down or keep in Disini v. Secretary of Justice (2014)?

## Short answer

- **"Service provider" is defined broadly**: any public or private entity that gives users "the
  ability to communicate by means of a computer system", and anyone who stores data for such a
  service. A chat server fits the words.
- **Section 13 (preservation):** "traffic data and subscriber information" must be preserved "for a
  minimum period of six (6) months from the date of the transaction"; content data for six months
  **from receipt of a law enforcement order** to preserve it; one six-month extension; kept
  confidential. The Supreme Court read the first part as a standing duty: "the law now requires
  service providers to keep traffic data and subscriber information relating to communication
  services for at least six months from the date of the transaction". So **traffic data
  (origin, destination, route, time, date, size, duration) and subscriber information are to be
  kept six months whether or not anyone asked; content only when ordered.**
- **Disini (11 February 2014; reconsideration denied with finality 22 April 2014)** struck down:
  Section 4(c)(3) (unsolicited commercial communications), **Section 12 (real-time collection of
  traffic data)**, **Section 19 (the Justice Department blocking data without a court)**, the
  aiding-or-abetting offence for child pornography, unsolicited commercial communications and
  online libel, online libel as to people who only receive and react to a post, and double
  prosecution for online libel and online child pornography. It **upheld** Section 13
  (preservation), Section 14 (disclosure under a court warrant within 72 hours), Section 15 (search
  and seizure under a warrant), Section 17 (destroying preserved data afterwards), Section 20
  (penalty for knowingly obstructing), and online libel for the original author.
- **A later law adds more.** The Anti-OSAEC and Anti-CSAEM Act (Republic Act No. 11930, which
  lapsed into law on 30 July 2022) puts duties on "internet intermediaries", a term that names
  "Participative network platform providers including social media intermediaries": a terms-of-service
  prohibition, six months' preservation of subscriber or registration information and traffic data,
  removal of child sexual abuse material within 24 hours of notice, a report to the Department of
  Justice within three days, and measures to "prevent, detect, respond or report" violations
  "compatible with the products and services they offer". It also repealed the Cybercrime Act's
  cybersex offence (Section 4(c)(1)), which Disini had upheld.
- **What this means for HumanityOS:** the united-humanity.us server keeps web logs about 3 days,
  holds no IP address in its database, and its chat log records an IP address only when someone hits
  a rate limit (that log rolls over at a size limit, about three weeks on 7 November 2026). If a village server or its operator is a Philippine "service
  provider" or "internet intermediary", **six months of traffic data and subscriber information
  could be required**, which pulls against keeping as little as possible. Whether these duties reach
  a free, volunteer-run server, especially one outside the Philippines, is not settled by the texts:
  **the most important lawyer's question in this set.**

## The findings

### 1. The definitions (Republic Act No. 10175, Section 3)

Source: Republic Act No. 10175, approved 12 September 2012,
https://lawphil.net/statutes/repacts/ra2012/ra_10175_2012.html (page last modified 22 November
2021; read 30 November 2026).

- "(n) Service provider refers to:" "(1) Any public or private entity that provides to users of its
  service the ability to communicate by means of a computer system; and" "(2) Any other entity that
  processes or stores computer data on behalf of such communication service or users of such
  service."
- "(o) Subscriber's information refers to any information contained in the form of computer data or
  any other form that is held by a service provider, relating to subscribers of its services other
  than traffic or content data and by which identity can be established:" including "(2) The
  subscriber's identity, postal or geographic address, telephone and other access numbers, any
  assigned network address, billing and payment information, available on the basis of the service
  agreement or arrangement".
- "(p) Traffic data or non-content data refers to any computer data other than the content of the
  communication including, but not limited to, the communication's origin, destination, route,
  time, date, size, duration, or type of underlying service."

### 2. Preservation, disclosure, search and destruction (Sections 13 to 17 and 20)

Same source.

- Section 13: "The integrity of traffic data and subscriber information relating to communication
  services provided by a service provider shall be preserved for a minimum period of six (6) months
  from the date of the transaction. Content data shall be similarly preserved for six (6) months
  from the date of receipt of the order from law enforcement authorities requiring its
  preservation." "Law enforcement authorities may order a one-time extension for another six (6)
  months". "The service provider ordered to preserve computer data shall keep confidential the order
  and its compliance."
- Section 14: "Law enforcement authorities, upon securing a court warrant, shall issue an order
  requiring any person or service provider to disclose or submit subscriber's information, traffic
  data or relevant data in his/its possession or control within seventy-two (72) hours from receipt
  of the order".
- Section 15, after a search and seizure warrant: "the law enforcement authorities may order any
  person who has knowledge about the functioning of the computer system and the measures to protect
  and preserve the computer data therein to provide, as is reasonable, the necessary information, to
  enable the undertaking of the search, seizure and examination."
- Section 17: "Upon expiration of the periods as provided in Sections 13 and 15, service providers
  and law enforcement authorities, as the case may be, shall immediately and completely destroy the
  computer data subject of a preservation and examination."
- Section 20: "Failure to comply with the provisions of Chapter IV hereof specifically the orders
  from law enforcement authorities shall be punished as a violation of Presidential Decree No. 1829
  with imprisonment of prision correctional in its maximum period or a fine of One hundred thousand
  pesos (Php100,000.00) or both, for each and every noncompliance with an order issued by law
  enforcement authorities."
- Section 21, jurisdiction over offences: "Jurisdiction shall lie if any of the elements was
  committed within the Philippines or committed with the use of any computer system wholly or partly
  situated in the country, or when by such commission any damage is caused to a natural or juridical
  person who, at the time the offense was committed, was in the Philippines."

### 3. Disini v. Secretary of Justice, G.R. No. 203335, 11 February 2014

Source: the decision (ponente Justice Abad), En Banc,
https://lawphil.net/judjuris/juri2014/feb2014/gr_203335_2014.html (page last modified 3 February
2018; read 30 November 2026).

- How the Court read Section 13: "By virtue of Section 13, however, the law now requires service
  providers to keep traffic data and subscriber information relating to communication services for
  at least six months from the date of the transaction and those relating to content data for at
  least six months from receipt of the order for their preservation."
- And why it let it stand: "the data that service providers preserve on orders of law enforcement
  authorities are not made inaccessible to users by reason of the issuance of such orders. The
  process of preserving data will not unduly hamper the normal transmission or use of the same."
- On Section 20: "the act of non-compliance, for it to be punishable, must still be done "knowingly
  or willfully."" "Thus, Section 20 is valid insofar as it applies to the provisions of Chapter IV
  which are not struck down by the Court."
- On Section 19: "The Court is therefore compelled to strike down Section 19 for being violative of
  the constitutional guarantees to freedom of expression and against unreasonable searches and
  seizures."
- The ruling, "WHEREFORE, the Court DECLARES:" "1. VOID for being UNCONSTITUTIONAL:" "a. Section
  4(c)(3) of Republic Act 10175 that penalizes posting of unsolicited commercial communications;"
  "b. Section 12 that authorizes the collection or recording of traffic data in real-time; and" "c.
  Section 19 of the same Act that authorizes the Department of Justice to restrict or block access
  to suspected Computer Data."
- Among the provisions declared "VALID and CONSTITUTIONAL": "i. Section 13 that permits law
  enforcement authorities to require service providers to preserve traffic data and subscriber
  information as well as specified content data for six months;" "j. Section 14 that authorizes the
  disclosure of computer data under a court-issued warrant;" "k. Section 15 that authorizes the
  search, seizure, and examination of computer data under a court-issued warrant;" "l. Section 17
  that authorizes the destruction of previously preserved computer data after the expiration of the
  prescribed holding periods;" and "m. Section 20 that penalizes obstruction of justice in relation
  to cybercrime investigations;".
- Online libel: "Section 4(c)(4) that penalizes online libel as VALID and CONSTITUTIONAL with respect
  to the original author of the post; but VOID and UNCONSTITUTIONAL with respect to others who
  simply receive the post and react to it".
- Aiding and abetting (Section 5): valid for the listed offences against computer systems, "but VOID
  and UNCONSTITUTIONAL with respect to Sections 4(c)(2) on Child Pornography, 4(c)(3) on Unsolicited
  Commercial Communications, and 4(c)(4) on online Libel."
- Section 7 (prosecution under both laws) left to actual cases, except online libel and online child
  pornography, where charging under both "constitutes a violation of the proscription against
  double jeopardy".

Note on reading: the dispositive line on Section 13 ("permits law enforcement authorities to
require service providers to preserve") reads as order-based, while the body of the decision
("the law now requires service providers to keep traffic data and subscriber information ... for at
least six months from the date of the transaction") reads as a standing duty for traffic data and
subscriber information. Both are quoted so a lawyer can weigh them.

### 4. The motions for reconsideration, 22 April 2014

Source: the resolution in the same case,
https://lawphil.net/judjuris/juri2014/apr2014/gr_203335_2014.html (page last modified 7 June 2014;
read 30 November 2026).

- "WHEREFORE, the Court DENIES with finality the various motions for reconsideration that both the
  petitioners and the respondents, represented by the Office of the Solicitor General, filed for
  lack of merit."

### 5. Internet intermediaries under Republic Act No. 11930 (2022)

Source: Republic Act No. 11930, the "Anti-Online Sexual Abuse or Exploitation of Children (OSAEC)
and Anti-Child Sexual Abuse or Exploitation Materials (CSAEM) Act.", which, as lawphil records it,
"Lapsed into law on JUL 30 2022 without the signature of the President",
https://lawphil.net/statutes/repacts/ra2022/ra_11930_2022.html (page last modified 7 October 2022;
read 30 November 2026). Found while checking for later laws that change Section 13; it was not
named in the brief.

- Section 3(p): "Internet intermediaries refer to persons or entities that provide infrastructure,
  platforms, access to, and host, transmit and index content, products and services originated by
  third parties on the internet. These include, among others:" the list ends "(6) Participative
  network platform providers including social media intermediaries."
- Section 9(a): "Internet intermediaries shall:" "(1) Adopt in their terms of service or service
  agreements with third-party users or creators of contents, products and services the prohibition
  of any form or any conduct of streaming or live-streaming of OSAEC and CSAEM in the use of their
  website, platform, server or facility".
- Section 9(a)(2): "Preserve within six (6) months from the date of the transaction extendible for
  another six (6) months or during the pendency of the case, all subscriber's or registration
  information and traffic data in its control and possession: Provided, That in the case of content
  data, the same shall be preserved within one (1) year, and upon notice by the competent authority,
  the preservation shall be extendible for another six (6) months". (The content-data clause says
  "preserved within one (1) year", which does not say plainly whether it is a standing duty or one
  triggered by a request; a lawyer's question.)
- Section 9(a)(3): "Immediately block access to, remove or take down the internet address, uniform
  resource locator (URL), websites or any content thereof containing CSAEM or involving streaming or
  live-streaming of OSAEC, within twenty-four (24) hours from receipt of notice from a competent
  authority or notice containing sufficient information to identify the content and its source".
- Section 9(a)(4): "Report to the Department of Justice (DOJ), within three (3) days, the internet
  address or websites blocked, removed or taken down, or any form of unusual data activity using its
  server or facility".
- Section 9(a)(6): "Develop, establish and install mechanisms or measures designed to prevent,
  detect, respond or report violations of this Act within their websites, platforms, applications,
  servers or facilities, compatible with the products and services they offer".
- Section 7 protects whoever acts on these duties: "Any person who has the responsibility of
  reporting cases under this Act, blocking an internet address, removing a website or domain, taking
  down of shared videos, pictures, or messages for the services provided by an internet
  intermediary, and providing information for the purpose of an investigation or prosecution of a
  case involving acts of OSAEC shall not be held civilly, criminally or administratively liable".
- Section 44: "Republic Act No. 9775 and Section 4 (c) (1) of Republic Act No. 10175, otherwise
  known as the "Cybercrime Prevention Act of 2012," are hereby repealed."
- Section 14 reaches some acts abroad: jurisdiction "even if committed outside the Philippines" when
  the offence was "commenced in the Philippines" or, abroad, by "a Filipino citizen, a permanent
  resident of the Philippines" against "a citizen of the Philippines".

## What is still unknown, and what would settle it

1. **Whether a free, volunteer-run chat server is a "service provider" (RA 10175) or an "internet
   intermediary" (RA 11930)**, and whether either reaches a server in Singapore or its operator
   abroad. The definitions fit the words; neither text speaks of size, payment or location. Settled
   by a Philippine lawyer's opinion. The Implementing Rules of RA 10175 (2015) and of RA 11930 may
   narrow or explain these terms; neither is on lawphil, and the official sites refused.
2. **Is the six-month duty standing or order-based?** The statute's first sentence and the Court's
   body text say standing for traffic data and subscriber information; the dispositive line says
   "permits law enforcement authorities to require". A lawyer, and the Implementing Rules, would
   settle it.
3. **What is "subscriber information" for a server with no sign-up?** The definition lists identity,
   address, telephone numbers, "any assigned network address" and billing, "available on the basis
   of the service agreement or arrangement". A HumanityOS server holds a public key and a chosen
   name, and sees IP addresses. Whether a key is subscriber information, and whether an IP address
   seen at connection is "assigned" by the service, is for a lawyer.
4. **The Supreme Court's Rule on Cybercrime Warrants** (2018), which governs how preservation and
   disclosure orders work in court, was not read (lawphil's index of administrative matters did not
   list it; the Court's sites refused).
5. **The scanning duty and end-to-end encryption.** Section 9(a)(6) asks for measures "compatible
   with the products and services they offer". Whether a service whose private messages the server
   cannot read meets it with measures on public rooms and reports alone is not answered by the text.

## Sources we could not reach

- https://sc.judiciary.gov.ph/robots.txt: CloudFront "403 ERROR", "Request blocked." Wanted: the
  Court's own copy of Disini and the Rule on Cybercrime Warrants (A.M. No. 17-11-03-SC).
- https://elibrary.judiciary.gov.ph/robots.txt: "403 Forbidden". Wanted: the same.
- https://www.officialgazette.gov.ph/robots.txt: a robot check page. Wanted: the official texts and
  the Implementing Rules of RA 10175.
- https://cicc.gov.ph/: its `robots.txt` was read (it allows `User-agent: *`), but the home page
  answered with a robot check. Wanted: the Implementing Rules of RA 10175.
- www.doj.gov.ph, cybercrime.doj.gov.ph: no connection. Wanted: the Office of Cybercrime's copy of
  the Implementing Rules and any guidance for intermediaries under RA 11930.

## What it means for this project

### Certain (from the texts)

- The Cybercrime Act's definition of "service provider" and RA 11930's definition of "internet
  intermediaries" are both wide enough, on their words, to include a chat server.
- Section 13 survived Disini; Sections 12 and 19 did not. No Justice Department blocking order
  without a court is valid under RA 10175, and real-time collection of traffic data under Section 12
  is void.
- A preservation order must be kept confidential; disclosure needs a court warrant and has a
  72-hour clock; preserved data must be destroyed when the period ends.
- RA 11930 asks intermediaries for a terms-of-service prohibition, 24-hour removal on notice, a
  three-day report to the Department of Justice, and measures to prevent, detect and report, and it
  shields those who act on these duties (Section 7).
- The current united-humanity.us server deletes its web logs "after about 3 days", holds no IP
  address in its database, and logs an IP address in its chat log only at a rate limit, the log
  reaching back about three weeks (`data/library/privacy_policy.md`, checked against the code on 7
  November 2026). All of that is far shorter than six months.

### Judgement calls (an AI's reading, to be checked)

- **Do not lengthen logs on a guess.** Keeping six months of traffic data for every villager is a
  real privacy cost and the project's rule is to protect people first. Ask the lawyer first; if the
  answer is yes, keep exactly what Section 3(p) and the lawyer name, for exactly six months, sealed,
  and say so in plain words on the privacy page.
- **A server in the Philippines makes these duties clearer and more likely to apply**; a server in
  Singapore run from abroad makes them less certain but does not remove them (RA 10175 Section 21
  and RA 11930 Section 14 reach some acts abroad, though those sections concern offences, not the
  preservation duty).
- **End-to-end sealed messages help here.** Content data is preserved only on order, and the server
  cannot give what it cannot read; Section 15's duty to "provide, as is reasonable, the necessary
  information" is a duty to explain how the system works, not, on its words, to break encryption.

### What the project should do or check

1. **Add RA 11930's prohibition to the terms** of any server that serves people in the Philippines:
   no streaming or live-streaming of child sexual abuse or exploitation (Section 9(a)(1)). The
   project's content policy (`docs/legal/content-policy.md`) is the place to check first.
2. **A way to receive notices** (an email address on the server's page) and a written 24-hour
   removal procedure for public rooms and shared files, with the three-day report to the Department
   of Justice. The app's report and moderation tools already exist; the procedure is the missing
   part.
3. **A written plan for orders**: who receives a preservation or disclosure order for that server,
   how confidentiality is kept, the 72-hour disclosure clock, and destruction when the period ends.
4. **Decide log retention with the lawyer's answer in hand** (above), and record it on the privacy
   page and in a dated note here.
5. **Never hand over data without a court warrant** for disclosure (Section 14), except where a law
   the lawyer names says otherwise (for example a subpoena under RA 11930 Section 9(a)(5) for
   subscriber information and traffic data in child exploitation cases).

## Questions for a lawyer

1. Is a free, volunteer-run HumanityOS chat server used by people in a Philippine village a
   "service provider" under RA 10175 Section 3(n), and an "internet intermediary" under RA 11930
   Section 3(p)? Does the answer change if the server is in Singapore and run from the United
   States?
2. Does Section 13 oblige such a provider to keep traffic data and subscriber information for six
   months from each transaction without any order, as the body of Disini reads it?
3. For a service with no sign-up, which data are "subscriber's information" under Section 3(o): a
   public key, a chosen name, an IP address seen at connection?
4. Does RA 11930 Section 9(a)(2) require content data to be kept for a year without a request?
5. Can a service whose private messages are end-to-end encrypted satisfy RA 11930 Section 9(a)(6)
   with measures on its public rooms and shared files, reports, and removal on notice?
6. What do the Implementing Rules of RA 10175 (2015) and of RA 11930 add to these duties?

**Not legal advice, again.** The definitions read wide and the retention duty may be real. Before a
server for the village is opened, a lawyer admitted in the Philippines should answer question 1 and
2, because the answer decides how long the server keeps its logs.
