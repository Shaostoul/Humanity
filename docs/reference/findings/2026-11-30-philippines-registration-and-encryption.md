# Must a messaging app or its users register in the Philippines, and does any Philippine law restrict encryption?

**Research date: 30 November 2026 (Pacific).** Every quotation below was read that day from the
page named beside it, never from memory.

**This is not legal advice.** It is an AI's reading of the statutes, written down with the words
that carry the meaning so that a lawyer (ideally one admitted in the Philippines) can check it. A
"no law requires this" answer can only be as good as the search behind it; the search is described
exactly so a lawyer can judge it.

Companion findings of the same day:
[`2026-11-30-philippines-data-privacy-act.md`](2026-11-30-philippines-data-privacy-act.md),
[`2026-11-30-singapore-pdpa-hosting.md`](2026-11-30-singapore-pdpa-hosting.md) and
[`2026-11-30-philippines-cybercrime-act-preservation.md`](2026-11-30-philippines-cybercrime-act-preservation.md).

**Method.** `curl -A "Claude-User (research tool)"`, `robots.txt` read first in a step of its own,
text extracted by script and every quotation checked against it. Statutes, rules and decisions were
read on lawphil.net, which the brief for this research named as an acceptable source (its
`robots.txt` returns "404 Not Found", so no rules). The Senate's and the House of Representatives'
sites, the Official Gazette and the National Telecommunications Commission were not read: the first
three answered with Cloudflare blocks or robot checks, and the Commission's `robots.txt` names
"User-agent: Claude-User" with "Disallow: /". The search for laws: the full text of each Act named
below, and the titles of every Republic Act on lawphil's yearly lists for 2022 to 2026 (2022: 319
lines naming an Act; 2026: 18 so far), searched by script for "social media", "online", "internet",
"digital", "cyber", "encrypt", "platform", "privacy", "telecommunication", "messag", "data" and
related words. Years before 2022 were searched only through the Acts named below.

## The question

Does any Philippine law require a messaging app, or the people who use one, to register (the SIM
Registration Act covers SIM cards: does it, or any other enacted law, reach apps or social media
accounts?), and does any Philippine law restrict encryption?

## Short answer

- **No enacted law found requires a messaging app's users to register with anyone.** The SIM
  Registration Act (Republic Act No. 11934, 10 October 2022) covers SIM cards bought from
  telecommunications companies, and nothing else: the words "social media" do not appear in it, and
  its implementing rules (an NTC memorandum circular) are scoped to "the registration of new existing
  SIMs of end-user with the respective PTEs." No title among the Republic Acts of 2022 to 2026 on
  lawphil's lists names registration of social media or app accounts.
- **Proposals:** an earlier 2022 version of SIM registration is reported to have also covered social
  media accounts and to have been vetoed; whatever became of it, the law that passed (RA 11934) has
  no such provision. **We could not confirm the earlier bill's text or its fate from a primary
  source today**: the Senate, the House and the Official Gazette all refused automated reading.
- **One registration law to check: the Konektadong Pinoy Act** (Republic Act No. 12234, 24 August
  2025) makes every "data transmission industry participant" register with the National
  Telecommunications Commission, and its "data transmission" "includes the provision of Voice over
  Internet Protocol (VoIP) services". It is aimed at networks (internet service providers, satellite
  operators, telecoms), a participant is one engaged in data transmission "as a form of economic
  activity", and the Act's implementing rules (November 2025) add "where the entity can physically or
  virtually operate, manage or control any relevant segment of the data transmission network". On
  those words a free, volunteer-run app whose server rides on someone else's network is very
  probably outside it; a lawyer should confirm because the app also carries voice calls.
- **Every villager on mobile data is already identified to their telecom company** under RA 11934,
  so "no sign-up" on HumanityOS does not make a phone anonymous to the network: a subpoena to the
  telecom (RA 11934 Section 10) can link an IP address to a registered SIM.
- **No Philippine law found restricts the use of encryption.** The Constitution protects the
  "privacy of communication and correspondence" except "upon lawful order of the court, or when
  public safety or order requires otherwise, as prescribed by law". The E-Commerce Act names
  "encryptions" as an ordinary security procedure, and the Data Privacy Act *requires* encryption
  for government agencies' off-site access to sensitive personal information. What exists are
  **court-ordered access powers**: interception and compelled production from telecoms and internet providers under the
  Anti-Terrorism Act (Section 16, upheld in 2021), search, seizure and an order to explain "the
  measures to protect and preserve the computer data" under the Cybercrime Act (Section 15), and
  RA 11930's duty on internet intermediaries to install measures to "prevent, detect, respond or
  report" child exploitation "compatible with the products and services they offer". None of these
  forbids end-to-end encryption or requires a way in.

## The findings

### 1. The SIM Registration Act covers SIM cards only

Source: Republic Act No. 11934, approved 10 October 2022,
https://lawphil.net/statutes/repacts/ra2022/ra_11934_2022.html (page last modified 26 November
2022; read 30 November 2026).

- Section 2: "Towards this end, the State shall require the registration of SIM for electronic
  devices by all users."
- Section 3(f): "SIM refers to a Subscriber Identity Module which is an embedded circuit that
  securely stores International Mobile Subscriber Identity (IMSI) and related keys or an electronic
  equivalent thereof, used to identify and authenticate subscribers on mobile devices, such as mobile
  phones and computers, and other electronic devices. For purposes of this Act, this shall include
  e-SIMS and other variations thereof".
- Section 3(d), who registers them: "Public Telecommunications Entity or PTE refers to any person,
  natural or juridical, government or private, engaged in the provision of telecommunications
  services to the public for compensation".
- Section 4: "In order to regulate the registration and use of SIMs, all end-users shall be required
  to register their SIMs with PTEs as a pre-requisite to the activation thereof, in accordance with
  the guidelines set forth under this Act."
- Section 10, when a telecom must disclose: "only upon the issuance of a subpoena by a competent
  authority pursuant to an investigation based on a sworn complaint that a specific mobile number was
  or is being used in the commission of a crime or that it was utilized as a means to commit a
  malicious, fraudulent or unlawful act, and that the complaint is unable to ascertain the identity
  of the perpetrator."
- A search of the whole text for "social media" finds nothing; "internet" appears only about
  registration facilities in remote areas.

Source: NTC Memorandum Circular No. 001-12-2022, the implementing rules, as lawphil hosts it,
https://lawphil.net/statutes/repacts/ra2022/irr_11934_2022.html (page last modified 3 January 2025;
read 30 November 2026). The NTC's own site bars Claude-User in its `robots.txt` and was not read.

- Section 2: "Scope. This Memorandum Circular prescribes the general rules and guidelines for the
  registration of new existing SIMs of end-user with the respective PTEs."
- What is covered: "All covered SIMs, including embedded SIMs (eSIMs), other variations/technologies
  and other future technologies thereof, which are provisioned by any PTE to provide SMS, voice, and
  /or data services are subject for registration."

### 2. The Konektadong Pinoy Act registers networks, and counts VoIP as data transmission

Source: Republic Act No. 12234, 24 August 2025,
https://lawphil.net/statutes/repacts/ra2025/ra_12234_2025.html (page last modified 25 August 2026;
read 30 November 2026). Found by the title search; not named in the brief.

- Section 1: "This Act shall be known as the "Konektadong Pinoy Act"."
- Section 3(h): "Data transmission refers to the process of sending and receiving digital or
  digitized analog signals over a communication medium to one (1) or more computing networks,
  communication or electronic devices. It enables the transfer and communication of devices in
  point-to-point, point-to-multipoint, and multipoint-to-multipoint environments. It includes the
  provision of Voice over Internet Protocol (VoIP) services but does not include the provisions of
  basic telephone services".
- Section 3(i): "Data transmission industry participant (DTIP) refers to any entity engaged in the
  provision of data transmission services as a form of economic activity."
- Section 4: "This Act shall apply to all DTIPs including but not limited to, VoIP service providers,
  internet service providers (ISPs), and SSPOs."
- Section 8(a): "All DTIPs shall be required to register with the NTC."
- Section 9: "All DTIPs shall adopt and comply with national and global best practices and standards
  on cybersecurity and be subject to a cybersecurity performance audit by the Cybersecurity Bureau of
  the DICT."

Source: the Act's Implementing Rules and Regulations, headed "[ IRR of REPUBLIC ACT NO. 12234,
November 05, 2025 ]" (lawphil's yearly list dates the entry 1 December 2025),
https://lawphil.net/statutes/repacts/ra2025/irr_12234_2025.html (read 30 November 2026).

- Section 4(m) of the rules narrows the participant to one that runs part of the network: "Data
  transmission industry participant or DTIP refers to any entity engaged in the provision of data
  transmission services as a form of economic activity, where the entity can physically or virtually
  operate, manage or control any relevant segment of the data transmission network."
- Section 4(l) keeps VoIP inside data transmission: "It includes the provision of voice over
  Internet protocol (VoIP) services but does not include the provision of basic telephone services".

### 3. The Constitution's privacy of communication

Source: the 1987 Constitution, Article III (Bill of Rights), Section 3,
https://lawphil.net/consti/cons1987.html (read 30 November 2026).

- "The privacy of communication and correspondence shall be inviolable except upon lawful order of
  the court, or when public safety or order requires otherwise, as prescribed by law."
- "Any evidence obtained in violation of this or the preceding section shall be inadmissible for any
  purpose in any proceeding."

### 4. Encryption in the statutes read

- **E-Commerce Act** (Republic Act No. 8792, approved 14 June 2000,
  https://lawphil.net/statutes/repacts/ra2000/ra_8792_2000.html): Section 11(b) treats encryption as
  an ordinary way of authenticating electronic documents, by proof that "an appropriate security
  procedure, when applicable was adopted and employed for the purpose of verifying the originator of
  an electronic data message and/or electronic document, or detecting error or alteration in the
  communication, content or storage of an electronic document or electronic data message from a
  specific point, which, using algorithm or codes, identifying words or numbers, encryptions, answers
  back or acknowledgement procedures, or similar security devices." No other mention of encryption.
- **Cybercrime Prevention Act** (RA 10175, Section 15, upheld in Disini; see the companion finding):
  after a search warrant, "the law enforcement authorities may order any person who has knowledge
  about the functioning of the computer system and the measures to protect and preserve the computer
  data therein to provide, as is reasonable, the necessary information, to enable the undertaking of
  the search, seizure and examination." The word "encrypt" does not appear in the Act.
- **Anti-Terrorism Act of 2020** (Republic Act No. 11479, approved 3 July 2020,
  https://lawphil.net/statutes/repacts/ra2020/ra_11479_2020.html, page last modified 12 February
  2022): Section 16 lets an agent, "upon a written order of the Court of Appeals", intercept "any
  private communications, conversation, discussion/s, data, information, messages in whatever form,
  kind or nature" of listed suspects, with this limit: "surveillance, interception and recording of
  communications between lawyers and clients, doctors and patients, journalists and their sources and
  confidential business correspondence shall not be authorized." The agent must also apply to that
  court "to compel telecommunications service providers (TSP) and internet service providers (ISP) to
  produce all customer information and identification records as well as call and text data records,
  content and other cellular or internet metadata of any person suspected". The word "encrypt" does
  not appear in the Act.
- **The Supreme Court on the Anti-Terrorism Act**, Calleja v. Executive Secretary, G.R. No. 252578,
  7 December 2021 (https://lawphil.net/judjuris/juri2021/dec2021/gr_252578_2021.html, read 30
  November 2026): the ruling declares unconstitutional only "The phrase in the proviso of Section 4"
  (on protest and dissent), "The second mode of designation found in paragraph 2 of Section 25", and
  the matching parts of the implementing rules. Section 16 is not among them.
- **RA 11930** (2022; see the companion finding): internet intermediaries must "Develop, establish
  and install mechanisms or measures designed to prevent, detect, respond or report violations of
  this Act within their websites, platforms, applications, servers or facilities, compatible with the
  products and services they offer". The word "encrypt" does not appear in the Act.
- **Data Privacy Act** (RA 10173, approved 15 August 2012,
  https://lawphil.net/statutes/repacts/ra2012/ra_10173_2012.html): Section 20(a) requires
  "reasonable and appropriate organizational, physical and technical measures intended for the
  protection of personal information". The Act names encryption once, and as a requirement, not a
  restriction, in Section 23(b)(3), for government agencies' off-site access to sensitive personal
  information: "(3) Encryption - Any technology used to store, transport or access sensitive
  personal information for purposes of off-site access approved under this subsection shall be
  secured by the use of the most secure encryption standard recognized by the Commission."

## What is still unknown, and what would settle it

1. **The earlier 2022 bill and what became of it** (reported vetoed). Settled by reading the
   President's veto message, if there was one, in the Official Gazette, or the Senate's bill page for
   the 18th Congress, in an ordinary browser. Cost: free, a
   few minutes. Until then, this finding says only that the law in force (RA 11934) has no social
   media provision.
2. **Bills pending in the 20th Congress** (the one sitting now) on social media registration,
   "fake accounts" or encryption were not searched: the Senate and House sites refused. A bill is
   not law, but a lawyer or a person with a browser could list them so the project knows what may
   come.
3. **Laws before 2022 not named here** (for example on telecommunications or wiretapping) were not
   searched by title. The Anti-Wiretapping Law (RA 4200) was not read. A Philippine lawyer would know
   whether any older law touches encryption.
4. **Whether a free app carrying voice calls is a "VoIP service provider"** under the Konektadong
   Pinoy Act. The rules' added words ("operate, manage or control any relevant segment of the data
   transmission network") point to no, but the Act's Section 4 names "VoIP service providers"
   outright and neither text says whether an app counts. Only the definitions of the rules were read,
   not every rule. Settled by a lawyer's opinion, or an NTC statement read in a browser.
5. **Whether lawphil's yearly lists are complete for 2025 and 2026.** They carried 216 and 18 lines
   naming Acts respectively; an Act missing from them would be missed here.

## Sources we could not reach

- https://legacy.senate.gov.ph/lis/bill_res.aspx?congress=18&q=SBN-2395 ("Maintenance", HTTP 403)
  and https://web.senate.gov.ph/ (Cloudflare "Sorry, you have been blocked"). The Senate's
  `robots.txt` itself was read and allows `User-agent: *` (it bars ClaudeBot, not Claude-User).
  Wanted: the 2022 SIM card bill as passed, its status, and pending bills on social media
  registration and encryption.
- https://www.congress.gov.ph/ (a robot check). Wanted: the House version of the same bills.
- https://www.officialgazette.gov.ph/ (a robot check). Wanted: the 2022 veto message.
- https://ntc.gov.ph/ and https://www.ntc.gov.ph/: not read, because their `robots.txt` disallows
  Claude-User. Wanted: the NTC's own copies of the SIM registration rules and any rules on VoIP or
  value-added service registration.

## What it means for this project

### Certain (from the texts)

- No law read requires a HumanityOS user, or HumanityOS, to register accounts with the government.
  The project's "no sign-up" design does not break any registration law found.
- SIM registration means each mobile number in the Philippines is tied to a registered person at the
  telecom, which can disclose it on a subpoena under RA 11934 Section 10.
- No law read forbids end-to-end encryption or requires a way for the authorities to read sealed
  messages. Courts can order interception and production from providers, and a provider can be told
  to explain how its system protects data.
- The Konektadong Pinoy Act's registration duty is written for networks and for data transmission
  "as a form of economic activity", and includes VoIP.

### Judgement calls (an AI's reading, to be checked)

- **Say plainly on the village server's privacy page** that HumanityOS asks for no phone number,
  name or email, but that by Philippine law every SIM is registered with the mobile network, so the
  network knows which phone connected; the server sees a phone's internet address briefly (see the
  privacy page for how long). That keeps "no sign-up" honest for people new to apps.
- **Voice calls do not seem to make a free app a "data transmission industry participant"**: the Act
  regulates the networks underneath, the rules tie a participant to controlling "any relevant segment
  of the data transmission network", and the project engages in no economic activity. But this is
  the one registration question with real doubt, and it is cheap for a lawyer to answer.
- **Court orders and encryption.** If served, the server can hand over what it holds (public rooms,
  keys, chosen names, short logs) and explain truthfully that it cannot open sealed private messages.
  The project should never promise a village that nothing can ever be disclosed; it can promise that
  private messages are sealed so that the server cannot read them.

### What the project should do or check

1. Add the SIM registration sentence (above) to the village server's privacy page, in plain words.
2. Ask the lawyer the Konektadong Pinoy question (below) before voice calls are offered on a server
   in the Philippines.
3. Write the server's response to a court order (who receives it, what can be handed over, the
   72-hour disclosure clock under the Cybercrime Act, and the plain statement that sealed messages
   cannot be opened by the server), beside the plan in the Cybercrime Act finding.
4. Have someone with a browser read what became of the earlier 2022 bill and list pending bills on
   social media registration, and record the result as a new dated finding.

## Questions for a lawyer

1. Does any Philippine law, in force today, require a messaging app or its users to register, or to
   verify users' identities, beyond the SIM Registration Act?
2. Is a free, volunteer-run app that carries voice calls over the internet a "VoIP service provider"
   or "data transmission industry participant" that must register with the NTC under the Konektadong
   Pinoy Act (RA 12234 Sections 3(h), 3(i), 4 and 8, and Section 4(m) of its rules)?
3. Does any Philippine law, or any court rule, require a provider to be able to decrypt users'
   communications, or forbid end-to-end encryption? Could an order under RA 10175 Section 15 or RA
   11479 Section 16 require the operator to change the software to give access?
4. Does RA 11930 Section 9(a)(6) oblige an end-to-end encrypted service to scan private messages, or
   is "compatible with the products and services they offer" enough to exclude that?
5. Are there pending bills (social media registration, "fake account" laws, encryption) that the
   project should watch?

**Not legal advice, again.** A negative answer from a limited search is a starting point, not a
clearance. A lawyer admitted in the Philippines should confirm it before a server for the village is
opened.
