# May HumanityOS learn a mouse or keyboard maker's private settings format, write its own code to change those settings, and publish the format as editable data?

**Research date: 13 December 2026 (Pacific).** Every source below was read that day. Each carries
its own published, decided or last-updated date beside it, which is often much older. If you are
reading this later, compare those dates with whatever has changed since.

**I am not a lawyer, and this is not legal advice.** It is a reading of public sources by an AI
working on the project, and nobody qualified has reviewed it. What the project should do is marked
as a judgement call, kept apart from what the sources say.

## The question

May HumanityOS, a free AGPL-3.0 program made in the United States and used worldwide, write its own
code that changes the settings stored in people's own mice and keyboards using each maker's private
settings format, learned (a) by reading the JavaScript of the maker's public browser settings page,
(b) by recording the USB traffic between the maker's own Windows app and a device the person owns, or
(c) from other open-source projects that already describe it, and may it publish those formats as
plain data files anyone can edit and share?

The concrete case: a SOLAKAKA E9 Pro mouse, whose settings page is
https://driver.yuandaxin-tech.com/HYX/E9PRO/ (a WebHID page). No device was connected for this
research.

## The short answer

**Probably yes, on the sources read, if the project takes the format and never the code, reads any
licence the person agreed to before using route (b), and stops for new research the day a device
needs encryption or a signature defeated.** In more detail:

- **The format itself is not protected by copyright** on every source read: a settings format (which
  command number does what, the message length, the checksum rule) is a "method of operation" or
  unoriginal command codes, not expression. US: 17 U.S.C. 102(b), *Lotus v. Borland*, *Mitel v.
  Iqtel* (arbitrary four-digit device command codes held unprotected). EU: Directive 2009/24/EC
  Article 1(2), and the Court of Justice in *SAS Institute* that "the format of data files" is not
  protected. China, where the E9 Pro's settings page is published: the software regulation's
  Article 6. Courts disagree on how far "method of operation" reaches (the Tenth Circuit declined the
  First Circuit's approach; the Supreme Court in *Google v. Oracle* assumed copyrightability without
  deciding it), but even the stricter court found device command codes unprotected.
- **The maker's code is protected.** The settings page's script states no licence at all, so it is
  all rights reserved: read it, never paste it.
- **Route (a), the public settings page, is the cleanest for the E9 Pro.** The page and its script
  state no licence or terms. Solakaka's site terms "govern your use of the website solakaka.com" and
  say nothing about software, drivers or reverse engineering; its driver centre has no terms page.
  Nothing is clicked or agreed.
- **Route (b), recording the maker's Windows app, is lawful in the EU and the UK even against a
  contract** (Directive Articles 5(3) and 8; UK Copyright, Designs and Patents Act sections 50BA and
  296A; *SAS Institute*). **In the US a clicked licence that forbids reverse engineering has been
  enforced** (*Bowers v. Baystate*, *Davidson v. Jung*, where the forbidden method included logging
  network traffic). So read the licence first. The copy of the E9 Pro's Windows app installed on the
  operator's computer carries no licence file and no licence words in its program or language
  files; whether its installer showed a licence page was not established.
- **Route (c), other open projects: facts may be taken from any of them, code only where the licence
  allows.** Facts are not copyrightable (*Feist*). The FSF's own table says code that is GPL-2.0
  *only* cannot be copied into a GPLv3 or AGPLv3 program ("NO"); GPL-2.0-or-later and LGPL code can,
  under GPLv3; MIT (Expat) code can, with its notice kept. None of them can be relabelled CC0, which
  is the licence of the project's `data/` folder, so device files must be written fresh from facts.
- **Publishing the facts as data is allowed on these sources.** The only statutory limits on sharing
  (US 1201(f)(3), EU Article 6(2)(b), UK 50B(3)(c)) apply to information got by circumvention or
  decompilation, and even then allow sharing where it is needed for interoperability. Trade-secret
  law treats reverse engineering of a lawfully held product as lawful (US 18 U.S.C. 1839(6)(B); EU
  Directive 2016/943 Article 3(1)(b), "except when otherwise contractually agreed").
- **Encryption changes the answer.** If a device locks its settings behind encryption or a
  signature, 17 U.S.C. 1201 applies, its interoperability exemption has failed in court (*Davidson*),
  and the appeals courts disagree on whether a link to infringement is needed (*Chamberlain* against
  *MDY*). The E9 Pro page's script contains no encryption calls (observation, not proof).
- **A wrong command that harms a device:** the AGPL disclaims warranty and liability only "to the
  extent permitted by applicable law"; the EU's new product liability law cannot be contracted out
  of, covers damage to other property such as the mouse, but leaves out free software supplied
  outside a commercial activity, and whether that exclusion covers this project is open. The
  maker's warranty may lawfully refuse damage the software caused (an inference from the FTC's rule).

## Finding 1: the E9 Pro settings page and its script state no licence or terms

- Source: https://driver.yuandaxin-tech.com/HYX/E9PRO/ and its one script,
  `assets/index-DS97s6EE.js` (1,005,622 bytes). The server gives both "Last-Modified: Mon, 11 May
  2026 01:37:50 GMT". The host has no `robots.txt` (HTTP 404), so it states no limit on reading.
- Observation (not a quotation): the page's title is "鼠标设置工具" ("mouse settings tool"). The
  only licence or copyright notices in the page and its script belong to the open-source libraries
  bundled into it: "@license MIT" (six times), "@license Modernizr 3.0.0pre (Custom Build) | MIT",
  "(c) 2018-present Yuxi (Evan) You and Vue contributors", "(c) 2024 Eduardo San Martin Morote" and
  "(c) 2025 Eduardo San Martin Morote". The words "terms", "agreement", "privacy", "disclaimer",
  "all rights reserved", 版权 (copyright), 协议 (agreement), 条款 (terms), 免责 (disclaimer) and 声明
  (statement) appear nowhere in it.
- Observation: the script talks to the device through the browser's WebHID interface (it contains
  "WebHID API is not supported in this browser", `sendFeatureReport` and `receiveFeatureReport`) and
  filters devices by "vendorId:1267" (hexadecimal 04F3, Finding 5). It contains no call to the
  browser's cryptography interface and none of the words encrypt, decrypt, AES, HMAC or SHA-256.
- Observation: the folder https://driver.yuandaxin-tech.com/HYX/ answers HTTP 403 (no index). A
  second page, `/HYX/E9PRO_Full/`, is built from the same template with a different script, which
  was not read.

## Finding 2: the page's publisher is a Shenzhen mouse-chip supplier that claims patents and states no terms

- Source: https://yuandaxin-tech.com/ (the same page is served at https://driver.yuandaxin-tech.com/),
  undated; no `robots.txt` (HTTP 404).
- Quotations, with my translations: the title "专业游戏鼠标方案提供商" ("professional gaming mouse
  solution provider"); the name "远大芯科技" (Yuandaxin Technology); "提供完整的SDK开发工具包"
  ("provides a complete SDK development kit"); "拥有50多项核心专利技术" ("holds more than 50 core
  patented technologies").
- Observation: it gives an address in Nanshan District, Shenzhen. Its claims are unverified
  marketing, and it names no patent. It states no terms of use, licence or copyright notice.

## Finding 3: Solakaka's terms cover its website and say nothing about software

- Source: [SOLAKAKA, Terms & Conditions](https://solakaka.com/pages/terms-conditions), undated;
  page footer "© 2026, SOLAKAKA". Its `robots.txt` reads "User-agent: *" then "Allow: /" for public
  pages.
- Scope: "These Terms of Service (“Terms”) govern your use of the website solakaka.com".
- The only copying clause, Section 2: "You agree not to reproduce, duplicate, copy, sell, resell, or
  exploit any portion of the Service or access to the Site without express written permission."
- Governing law, Section 18: "These Terms are governed by the laws of the United States, without
  regard to conflict of laws principles."
- Observation: the terms never mention software, drivers, the web driver, firmware or reverse
  engineering, and they say nothing about the settings page, which is on another company's host
  (Finding 2).

## Finding 4: Solakaka's driver centre and FAQ state no terms; the warranty is one year

- Source: [SOLAKAKA Driver Center](https://solakakadriver.com/), undated; footer "© 2026, SOLAKAKA
  Driver Download". Its `robots.txt` reads "Allow: /" for public pages.
- Quotations: "Find the software, web drivers, and firmware for your SOLAKAKA device." For the E9 Pro:
  "Software packages are shared with E9. Match the web driver to your device version." It links the
  web drivers on driver.yuandaxin-tech.com (`/HYX/E9PRO` and `/HYX/E9PRO_Full`), Windows packages
  `E9PRO_Mouse_Full_V2.2.10.exe` and `E9PRO_Mouse_V2.2.9.rar`, and two E9 Pro firmware files.
- Observation: the page shows no terms, licence or agreement; https://solakakadriver.com/policies/terms-of-service
  and `/pages/terms-conditions` answer HTTP 404 (only a privacy policy exists).
- Source: [SOLAKAKA, FAQs](https://solakaka.com/pages/faqs), undated. Quotations: "All of our products
  come with a one-year warranty."; on the E9 Pro, "Settings are stored in the mouse's onboard
  memory, not on your computer."; "the web driver requires HID device access (accept the pop-up in
  Chrome/Edge)".

## Finding 5: the vendor number the page looks for belongs to Elan Microelectronics

- Source: [the USB ID list](http://www.linux-usb.org/usb.ids), "Version: 2026.11.25". Quotation:
  "04f3  Elan Microelectronics Corp."
- Weight: this is the community-kept list, not the USB Implementers Forum's own register. It means
  only that the settings page expects devices reporting Elan's vendor number; whose firmware the mouse
  runs was not established.

## Finding 6: the E9 Pro's Windows app carries no licence text and names a third company

- Source: the copy of the app version 2.2.9 installed on the operator's computer on 13 December 2026
  from `E9PRO_Mouse_V2.2.9.rar` (Finding 4); its program file `GamingMS.exe` is dated 6 May 2026.
  Read as files only; nothing was run.
- Quotations from the program's version information: CompanyName "youtaidu", FileDescription
  "TSG908 mouse", LegalCopyright "COPYRIGHT ? 2024 youtaidu Co.,Ltd" (the question mark is in the
  file, probably a lost © sign).
- Observation: the install folder holds no licence, EULA or readme file. No licence wording was
  found in the program's text (searched as ASCII, UTF-16 and GBK), its Chinese and English language
  files or the uninstaller's record: none of license, agreement, 协议 (agreement), 许可 (licence),
  条款 (terms) or 版权 (copyright) outside the version line above. The uninstaller files show an Inno
  Setup installer. Whether that installer displayed a licence page before installing was not
  established (Open question 1).

## Finding 7: US copyright does not protect a method of operation

- Source: [17 U.S.C. 102(b)](https://www.law.cornell.edu/uscode/text/17/102), enacted 1976, amended
  1990.
- Quotation: "In no case does copyright protection for an original work of authorship extend to any
  idea, procedure, process, system, method of operation, concept, principle, or discovery, regardless
  of the form in which it is described, explained, illustrated, or embodied in such work."

## Finding 8: *Lotus v. Borland*, the commands that operate a program are a method of operation

- Source: *Lotus Development Corp. v. Borland International, Inc.*, 49 F.3d 807 (1st Cir.), "Decided
  March 9, 1995", read at [Public.Resource.Org](https://law.resource.org/pub/us/case/reporter/F3/049/49.F3d.807.93-2214.html).
- Quotations: "We think that "method of operation," as that term is used in Sec. 102(b), refers to
  the means by which a person operates something, whether it be a car, a food processor, or a
  computer." and "We hold that the Lotus menu command hierarchy is an uncopyrightable "method of
  operation.""
- The same opinion keeps the code itself protected: "Thus the Lotus 1-2-3 code is not a
  uncopyrightable "method of operation.""
- Its fate, as *Mitel* (Finding 9) records it: "aff'd without opinion by an evenly divided Court, 516
  U.S. 233".

## Finding 9: *Mitel v. Iqtel*, a device's command codes are unprotected, though this court rejects *Lotus*'s test

- Source: *Mitel, Inc. v. Iqtel, Inc.*, 124 F.3d 1366 (10th Cir.), "Sept. 22, 1997", read at
  [Public.Resource.Org](https://law.resource.org/pub/us/case/reporter/F3/124/124.F3d.1366.95-1394.html).
- What was at issue: "the protectability of a set of four-digit numeric instructions known as
  "command codes." Mitel created these command codes to access the features of a piece of
  telecommunications hardware known as a call controller."
- The disagreement with *Lotus*: "Thus, we decline to adopt the Lotus court's approach to section
  102(b), and continue to adhere to our abstraction-filtration-comparison approach."
- The result anyway: "much of the expression in Mitel's command codes was dictated by the
  proclivities of technicians and limited by significant hardware, compatibility, and industry
  requirements." and "The doctrines of originality and scenes a faire render Mitel's command codes
  unprotected by copyright."

## Finding 10: *Google v. Oracle* assumed an interface was copyrightable and found its reuse fair

- Source: *Google LLC v. Oracle America, Inc.*, 593 U.S. 1, "Argued October 7, 2020--Decided April 5,
  2021", the Court's own [slip opinion](https://www.supremecourt.gov/opinions/20pdf/18-956_d18f.pdf).
- What it did not decide: "The Federal Circuit held in Oracle's favor (i.e., that the portion is
  copyrightable and Google's copying did not constitute a "fair use"). In reviewing that decision, we
  assume, for argument's sake, that the material was copyrightable." and "We shall assume, but purely
  for argument's sake, that the entire Sun Java API falls within the definition of that which can be
  copyrighted."
- What it decided: "But we hold that the copying here at issue nonetheless constituted a fair use."
- How it described the reverse-engineering cases: *Connectix* as "applying fair use to intermediate
  copying necessary to reverse engineer access to unprotected functional elements within a program";
  and "the reimplementation of a user interface allows creative new computer code to more easily
  enter the market."
- Reading (mine): the Federal Circuit's 2014 holding that the Java interface was copyrightable was
  neither affirmed nor reversed on that point (its opinion was not read, see Sources not reached).

## Finding 11: *Sega v. Accolade* and *Sony v. Connectix*, copying code to learn how it talks is fair use

- Source: *Sega Enterprises Ltd. v. Accolade, Inc.*, 977 F.2d 1510 (9th Cir.), "Decided Oct. 20,
  1992. As Amended Jan. 6, 1993.", read at [OpenJurist](https://openjurist.org/977/f2d/1510). The
  Ninth Circuit covers Washington State, where the project is run.
- Quotations: "we conclude that, when the person seeking the understanding has a legitimate reason
  for doing so and when no other means of access to the unprotected elements exists, such disassembly
  is as a matter of law a fair use of the copyrighted work."; Accolade copied "solely in order to
  discover the functional requirements for compatibility with the Genesis console — aspects of
  Sega’s programs that are not protected by copyright."; Accolade "did not seek to avoid paying a
  customarily charged fee for use of those procedures, nor did it simply copy Sega’s code; rather, it
  wrote its own procedures based on what it had learned through disassembly."
- The limit: "Our conclusion does not, of course, insulate Accolade from a claim of copyright
  infringement with respect to its finished products."
- Source: *Sony Computer Entertainment, Inc. v. Connectix Corp.*, 203 F.3d 596 (9th Cir.), "Filed
  February 10, 2000", read at [OpenJurist](https://openjurist.org/203/f3d/596).
- Quotations: object code "also contains ideas and performs functions that are not entitled to
  copyright protection."; and, on watching a program run rather than disassembling it, "We see no
  reason to distinguish observation of copyrighted software in an emulated computer environment."

## Finding 12: *Feist*, facts are free; a compilation's protection is thin

- Source: *Feist Publications, Inc. v. Rural Telephone Service Co.*, 499 U.S. 340, "Decided March 27,
  1991", read at [Cornell LII](https://www.law.cornell.edu/supremecourt/text/499/340).
- Quotations: "The first is that facts are not copyrightable; the other, that compilations of facts
  generally are." and "This inevitably means that the copyright in a factual compilation is thin.
  Notwithstanding a valid copyright, a subsequent compiler remains free to use the facts contained in
  another's publication to aid in preparing a competing work, so long as the competing work does not
  feature the same selection and arrangement."

## Finding 13: 17 U.S.C. 1201 and its interoperability exemption

- Source: [17 U.S.C. 1201](https://www.law.cornell.edu/uscode/text/17/1201), added 1998, last amended
  by Pub. L. 106–113 (1999).
- The ban, (a)(1)(A): "No person shall circumvent a technological measure that effectively controls
  access to a work protected under this title."
- When a measure counts, (a)(3)(B): "a technological measure “effectively controls access to a work”
  if the measure, in the ordinary course of its operation, requires the application of information,
  or a process or a treatment, with the authority of the copyright owner, to gain access to the
  work."
- Fair use untouched, (c)(1): "Nothing in this section shall affect rights, remedies, limitations, or
  defenses to copyright infringement, including fair use, under this title."
- The exemption, (f)(1): "a person who has lawfully obtained the right to use a copy of a computer
  program may circumvent a technological measure that effectively controls access to a particular
  portion of that program for the sole purpose of identifying and analyzing those elements of the
  program that are necessary to achieve interoperability of an independently created computer
  program with other programs, and that have not previously been readily available to the person
  engaging in the circumvention".
- Sharing, (f)(3): "The information acquired through the acts permitted under paragraph (1), and the
  means permitted under paragraph (2), may be made available to others if the person referred to in
  paragraph (1) or (2), as the case may be, provides such information or means solely for the
  purpose of enabling interoperability of an independently created computer program with other
  programs, and to the extent that doing so does not constitute infringement under this title or
  violate applicable law other than this section."
- Definition, (f)(4): "the term “interoperability” means the ability of computer programs to exchange
  information, and of such programs mutually to use the information which has been exchanged."

## Finding 14: the appeals courts disagree on whether 1201 needs a link to infringement

- Source: *Chamberlain Group, Inc. v. Skylink Technologies, Inc.*, 381 F.3d 1178 (Fed. Cir.),
  "DECIDED: August 31, 2004", read at [OpenJurist](https://openjurist.org/381/f3d/1178/chamberlain-group-inc-v-skylink-technologies-inc)
  (garage door openers).
- Quotations: "Chamberlain's proposed construction would allow any manufacturer of any product to add
  a single copyrighted sentence or software fragment to its product, wrap the copyrighted material in
  a trivial "encryption" scheme, and thereby gain the right to restrict consumers' rights to use its
  products in conjunction with competing products." and "We conclude that 17 U.S.C. § 1201 prohibits
  only forms of access that bear a reasonable relationship to the protections that the Copyright Act
  otherwise affords copyright owners."
- Source: *MDY Industries, LLC v. Blizzard Entertainment, Inc.* (9th Cir.), "Filed December 14, 2010"
  and "Amended February 17, 2011", the court's own [amended opinion](https://cdn.ca9.uscourts.gov/datastore/opinions/2011/02/17/09-15932.pdf).
- Quotation: "While we appreciate the policy considerations expressed by the Federal Circuit in
  Chamberlain, we are unable to follow its approach because it is contrary to the plain language of
  the statute."
- Reading (mine): in the Ninth Circuit, defeating a real access control can breach 1201(a)(1) even
  where nothing is infringed.

## Finding 15: *Davidson v. Jung*, the interoperability exemption failed and the licence was enforced

- Source: *Davidson & Associates v. Jung*, 422 F.3d 630 (8th Cir.), "Filed: September 1, 2005", read
  at [OpenJurist](https://openjurist.org/422/f3d/630).
- The licences: an End User License Agreement and Terms of Use, "both of which prohibit reverse
  engineering", accepted with "a button with the text, "I Agree"".
- The method included traffic logging: the developers used "a program called "tcpdump" to log
  communications between Blizzard games and the Battle.net server."
- Contract: "By signing the TOUs and EULAs, Appellants expressly relinquished their rights to reverse
  engineer."
- The exemption: "Appellants failed to establish a genuine issue of material fact as to the
  applicability of the interoperability exception." The facts behind that: the emulator let users
  "access Battle.net mode features without a valid or unique CD key".

## Finding 16: *Bowers v. Baystate*, a shrink-wrap ban on reverse engineering was enforced, over a dissent

- Source: *Bowers v. Baystate Technologies, Inc.*, 320 F.3d 1317 (Fed. Cir., applying First Circuit
  law), "Decided Jan. 29, 2003", read at [OpenJurist](https://openjurist.org/320/f3d/1317).
- Majority: "The shrink-wrap license agreement prohibited, inter alia, all reverse engineering of Mr.
  Bowers’ software, protection encompassing but more extensive than copyright protection, which
  prohibits only certain copying." Its rule, as *Davidson* quotes it: "[P]rivate parties are free to
  contractually forego the limited ability to reverse engineer a software product under the
  exemptions of the Copyright Act [,]".
- Dissent (Judge Dyk): "A state is not free to eliminate the fair use defense. Enforcement of a total
  ban on reverse engineering would conflict with the Copyright Act itself by protecting otherwise
  unprotectable material." He accepted only negotiated contracts: "a state can permit parties to
  contract away a fair use defense or to agree not to engage in uses of copyrighted material that are
  permitted by the copyright law, if the contract is freely negotiated."

## Finding 17: *Nguyen v. Barnes & Noble*, website terms nobody is asked to accept bind weakly

- Source: *Nguyen v. Barnes & Noble Inc.*, 763 F.3d 1171 (9th Cir.), "Filed August 18, 2014", the
  court's own [opinion](https://cdn.ca9.uscourts.gov/datastore/opinions/2014/08/18/12-56628.pdf).
- Quotation: "we therefore hold that where a website makes its terms of use available via a
  conspicuous hyperlink on every page of the website but otherwise provides no notice to users nor
  prompts them to take any affirmative action to demonstrate assent, even close proximity of the
  hyperlink to relevant buttons users must click on--without more--is insufficient to give rise to
  constructive notice." And: "the onus must be on website owners to put users on notice of the terms
  to which they wish to bind consumers."

## Finding 18: trade-secret law, US and EU, treats reverse engineering as lawful

- Source: [18 U.S.C. 1839](https://www.law.cornell.edu/uscode/text/18/1839) (Defend Trade Secrets Act
  definitions), added 1996, amended 2016. Quotation, (6)(B): the term "improper means" "does not
  include reverse engineering, independent derivation, or any other lawful means of acquisition".
- Source: Directive (EU) 2016/943 of 8 June 2016 on trade secrets (Official Journal L 157,
  15.6.2016), read from the [EU Publications Office](https://publications.europa.eu/resource/celex/32016L0943).
- Article 2(1)(a), what a trade secret must be: "it is secret in the sense that it is not, as a body or
  in the precise configuration and assembly of its components, generally known among or readily
  accessible to persons within the circles that normally deal with the kind of information in
  question;"
- Article 3(1)(b), lawful acquisition: "observation, study, disassembly or testing of a product or
  object that has been made available to the public or that is lawfully in the possession of the
  acquirer of the information who is free from any legally valid duty to limit the acquisition of the
  trade secret;"
- Recital 16: "Reverse engineering of a lawfully acquired product should be considered as a lawful
  means of acquiring information, except when otherwise contractually agreed."

## Finding 19: the EU software directive, observation and decompilation, and contracts that cannot remove them

- Source: Directive 2009/24/EC of 23 April 2009 on the legal protection of computer programs
  (codified version; Official Journal L 111, 5.5.2009), read from the
  [EU Publications Office](https://publications.europa.eu/resource/celex/32009L0024).
- Article 1(2): "Ideas and principles which underlie any element of a computer program, including
  those which underlie its interfaces, are not protected by copyright under this Directive."
- Article 5(3): "The person having a right to use a copy of a computer program shall be entitled,
  without the authorisation of the rightholder, to observe, study or test the functioning of the
  program in order to determine the ideas and principles which underlie any element of the program if
  he does so while performing any of the acts of loading, displaying, running, transmitting or
  storing the program which he is entitled to do."
- Article 6(1), decompilation: allowed where "reproduction of the code and translation of its form
  within the meaning of points (a) and (b) of Article 4(1) are indispensable to obtain the information
  necessary to achieve the interoperability of an independently created computer program with other
  programs", on conditions including "(b) the information necessary to achieve interoperability has
  not previously been readily available".
- Article 6(2), its limits: the information may not be "(b) to be given to others, except when
  necessary for the interoperability of the independently created computer program; or (c) to be used
  for the development, production or marketing of a computer program substantially similar in its
  expression, or for any other act which infringes copyright."
- Article 8, second paragraph: "Any contractual provisions contrary to Article 6 or to the exceptions
  provided for in Article 5(2) and (3) shall be null and void." Its first paragraph keeps "patent
  rights" and "the law of contract" otherwise untouched.
- Recital 15, the purpose: "An objective of this exception is to make it possible to connect all
  components of a computer system, including those of different manufacturers, so that they can work
  together."

## Finding 20: *SAS Institute*, data file formats are not protected and a licence cannot stop observation

- Source: Court of Justice of the EU (Grand Chamber), *SAS Institute Inc. v. World Programming Ltd*,
  Case C-406/10, judgment of 2 May 2012, read from the
  [EU Publications Office](https://publications.europa.eu/resource/celex/62010CJ0406). It interprets
  the 1991 directive that 2009/24/EC codified.
- Ruling 1: "neither the functionality of a computer program nor the programming language and the
  format of data files used in a computer program in order to exploit certain of its functions
  constitute a form of expression of that program and, as such, are not protected by copyright in
  computer programs for the purposes of that directive."
- Paragraph 51: "Article 5(3) of Directive 91/250 seeks to ensure that the ideas and principles which
  underlie any element of a computer program are not protected by the owner of the copyright by means
  of a licensing agreement."
- Ruling 3, on copying from a manual: reproducing "certain elements described in the user manual for
  another computer program protected by copyright is capable of constituting an infringement of the
  copyright in the latter manual if" it "constitutes the expression of the intellectual creation of the
  author of the user manual".

## Finding 21: the UK, the same rights in sections 50BA, 50B and 296A

- Source: Copyright, Designs and Patents Act 1988, [section 50BA](https://www.legislation.gov.uk/ukpga/1988/48/section/50BA)
  (inserted 31.10.2003), [section 50B](https://www.legislation.gov.uk/ukpga/1988/48/section/50B)
  (inserted 1.1.1993) and [section 296A](https://www.legislation.gov.uk/ukpga/1988/48/section/296A)
  (inserted 1993, (1)(c) substituted 2003); each page says "There are currently no known outstanding
  effects".
- 50BA(1): "It is not an infringement of copyright for a lawful user of a copy of a computer program to
  observe, study or test the functioning of the program in order to determine the ideas and principles
  which underlie any element of the program if he does so while performing any of the acts of
  loading, displaying, running, transmitting or storing the program which he is entitled to do."
- 50BA(2): "Where an act is permitted under this section, it is irrelevant whether or not there exists
  any term or condition in an agreement which purports to prohibit or restrict the act (such terms
  being, by virtue of section 296A, void)."
- 50B covers only "a computer program expressed in a low level language", and its conditions fail if
  the user "(c) supplies the information obtained by the decompiling to any person to whom it is not
  necessary to supply it in order to achieve the permitted objective".
- 296A(1): a term "shall be void in so far as it purports to prohibit or restrict" among others "(c)
  the observing, studying or testing of the functioning of the program in accordance with section
  50BA."

## Finding 22: China, the maker's home, protects neither methods of operation nor study by running

- Source: 计算机软件保护条例 (Regulations on the Protection of Computer Software), "2001年12月20日中华人民共和国国务院令第339号公布"
  (published by State Council Decree No. 339 on 20 December 2001) and revised in 2011 and 2013, read
  on the [Cyberspace Administration of China's site](https://www.cac.gov.cn/2013-02/08/c_126468744.htm).
  Translations are mine.
- Article 6: "本条例对软件著作权的保护不延及开发软件所用的思想、处理过程、操作方法或者数学概念等。"
  ("The protection of software copyright under these Regulations does not extend to the ideas,
  processes, methods of operation or mathematical concepts used in developing software.")
- Article 17: "为了学习和研究软件内含的设计思想和原理，通过安装、显示、传输或者存储软件等方式使用软件的，可以不经软件著作权人许可，不向其支付报酬。"
  ("Software may be used by installing, displaying, transmitting or storing it in order to learn and
  study the design ideas and principles it contains, without the copyright holder's permission and
  without paying remuneration.")
- Not read: whether Chinese contract law lets a licence override Article 17.

## Finding 23: what the GPL family reaches, in its own words

- Source: [GNU GPL version 2](https://www.gnu.org/licenses/old-licenses/gpl-2.0.txt), "Version 2,
  June 1991". Section 0: "Activities other than copying, distribution and modification are not
  covered by this License; they are outside its scope." Section 9: "If the Program specifies a version
  number of this License which applies to it and "any later version", you have the option of following
  the terms and conditions either of that version or of any later version published by the Free
  Software Foundation."
- Source: GNU AGPL version 3, "19 November 2007", as this repository's `LICENSE` carries it. Section
  0: "To "modify" a work means to copy from or adapt all or part of the work in a fashion requiring
  copyright permission". Section 2: "This License acknowledges your rights of fair use or other
  equivalent, as provided by copyright law." Section 13: "you have permission to link or combine any
  covered work with a work licensed under version 3 of the GNU General Public License into a single
  combined work".

## Finding 24: the FSF's compatibility answers for an AGPL-3.0 program

- Source: [FSF, Various Licenses and Comments about Them](https://www.gnu.org/licenses/license-list.html),
  "$Date: 2026/04/22 06:55:32 $".
- GPLv2: "Please note that GPLv2 is, by itself, not compatible with GPLv3. However, most software
  released under GPLv2 allows you to use the terms of later versions of the GPL as well."
- AGPLv3: "Please note that the GNU AGPL is not compatible with GPLv2."
- LGPLv2.1: "It is compatible with GPLv2 and GPLv3." LGPLv3: "It is compatible with GPLv3."
- Expat ("MIT"): "This is a lax, permissive non-copyleft free software license, compatible with the
  GNU GPL."
- Source: [FSF, GPL FAQ, compatibility matrix](https://www.gnu.org/licenses/gpl-faq.html#AllCompatibility),
  "$Date: 2026/01/13 15:26:29 $". "Each place that the matrix states GPLv3, the same statement about
  compatibility is true for AGPLv3 as well." Its definition: "When we say "copy code," we mean just
  that: you're taking a section of code from one source, with or without modification, and inserting
  it into your own program". For a project under "GPLv3 or later", copying code under "GPLv2 only" is
  "NO"; under "GPLv2 or later" it is "OK"; under "LGPLv2.1 only" it is "OK: Convey copied code under
  GPLv3 or later"; under "LGPLv3" it is "OK: Combination is under GPLv3".

## Finding 25: what the open device projects are licensed under

All read through GitHub's interface on 13 December 2026.

- libratbag (mouse configuration on Linux): `COPYING` (last changed 2017-06-29), "Copyright © 2015-2017
  Red Hat, Inc." with the MIT condition: "The above copyright notice and this permission notice
  (including the next paragraph) shall be included in all copies or substantial portions of the
  Software." Its device descriptions are plain data files (126 in `data/devices/`); for example
  `logitech-g502-hero.device` reads "Name=Logitech G502 Hero", "DeviceMatch=usb:046d:c08b",
  "Driver=hidpp20". The protocol itself lives in its C drivers.
- OpenRGB (lighting, GitHub mirror, pushed 2026-12-12): `ResourceManager.cpp` carries
  "SPDX-License-Identifier: GPL-2.0-or-later".
- OpenRazer (Razer devices, pushed 2026-12-08): `driver/razermouse_driver.c` carries
  "SPDX-License-Identifier: GPL-2.0-or-later".
- Solaar (Logitech devices, pushed 2026-08-18): `lib/logitech_receiver/hidpp20.py` says, over two
  comment lines, "either version 2 of the License, or" and "(at your option) any later version."
- The Linux kernel's HID drivers differ file by file: `drivers/hid/hid-logitech-hidpp.c` carries
  "SPDX-License-Identifier: GPL-2.0-only"; `drivers/hid/hid-steelseries.c` carries
  "SPDX-License-Identifier: GPL-2.0-or-later".
- Source: this repository's [`LICENSING.md`](../../../LICENSING.md) (last changed 5 December 2026):
  plain data in `data/` is under "CC0 1.0 Universal", which asks "No conditions at all: nothing to
  credit, nothing to share back."

## Finding 26: the AGPL's own warranty and liability terms

- Source: GNU AGPL version 3, this repository's `LICENSE`.
- Section 15: "THERE IS NO WARRANTY FOR THE PROGRAM, TO THE EXTENT PERMITTED BY APPLICABLE LAW." and
  "THE ENTIRE RISK AS TO THE QUALITY AND PERFORMANCE OF THE PROGRAM IS WITH YOU."
- Section 16: "IN NO EVENT UNLESS REQUIRED BY APPLICABLE LAW OR AGREED TO IN WRITING WILL ANY COPYRIGHT
  HOLDER, OR ANY OTHER PARTY WHO MODIFIES AND/OR CONVEYS THE PROGRAM AS PERMITTED ABOVE, BE LIABLE TO
  YOU FOR DAMAGES".
- Section 17: "If the disclaimer of warranty and limitation of liability provided above cannot be given
  local legal effect according to their terms, reviewing courts shall apply local law that most closely
  approximates an absolute waiver of all civil liability in connection with the Program, unless a
  warranty or assumption of liability accompanies a copy of the Program in return for a fee."

## Finding 27: the EU's product liability law covers damage software does to other property, but not non-commercial free software

- Source: Directive (EU) 2024/2853 of 23 October 2024 on liability for defective products (Official
  Journal L, 18.11.2024), read from the [EU Publications Office](https://publications.europa.eu/resource/celex/32024L2853).
  The project's earlier finding [`2026-10-30-wip-warning-and-liability.md`](2026-10-30-wip-warning-and-liability.md)
  read the same text for the unfinished-software warning.
- Article 2(2): "This Directive does not apply to free and open-source software that is developed or
  supplied outside the course of a commercial activity."
- Article 6(1)(b), damage covered: "damage to, or destruction of, any property, except: (i) the
  defective product itself;" (the other exceptions are a product damaged by its own maker's
  integrated component, and property used only for work).
- Article 15: "Member States shall ensure that the liability of an economic operator pursuant to this
  Directive is not, in relation to the injured person, limited or excluded by a contractual provision
  or by national law."

## Finding 28: a US maker's warranty and software that is not the maker's

- Source: [15 U.S.C. 2302(c)](https://www.law.cornell.edu/uscode/text/15/2302) (Magnuson-Moss Warranty
  Act), 1975, amended 2015. Quotation: "No warrantor of a consumer product may condition his written or
  implied warranty of such product on the consumer’s using, in connection with such product, any
  article or service (other than article or service provided without charge under the terms of the
  warranty) which is identified by brand, trade, or corporate name".
- Source: [16 CFR 700.10](https://www.law.cornell.edu/cfr/text/16/700.10), the FTC's interpretation,
  1977, amended 2015. Quotation, (c): "a warrantor cannot, as a matter of law, avoid liability under a
  written warranty where a defect is unrelated to the use by a consumer of “unauthorized” articles or
  service."
- Observation: neither text says whether settings software counts as an "article or service"; the
  rule's words reach defects "unrelated" to such use, which leaves room to refuse damage that is
  related.

## Finding 29: radio rules put user-reachable settings on the maker

- Source: [47 CFR 15.15(b)](https://www.law.cornell.edu/cfr/text/47/15.15), 1989, amended 2005.
  Quotation: "an intentional or unintentional radiator must be constructed such that the adjustments
  of any control that is readily accessible by or intended to be accessible to the user will not cause
  operation of the device in violation of the regulations."
- Observation: the E9 Pro works over a USB receiver and Bluetooth as well as a cable (Finding 4's
  FAQ). Which settings the page sends was not studied here, so whether any of them touches radio power
  or channel is open.

## What is still unknown, and what would settle it

1. **Whether the E9 Pro's Windows installer showed a licence page that forbids reverse engineering.**
   Nothing installed carries one (Finding 6). Settle: the operator, who installed it on 13 December
   2026, says whether he clicked through a licence; or someone opens the installer to its first pages
   and cancels, copying any licence text into a dated addendum. Cost: minutes. It matters only for
   route (b) in the US.
2. **Whether a clicked US licence term against reverse engineering would be enforced in the Ninth
   Circuit.** *Bowers* (Federal Circuit, First Circuit law) and *Davidson* (Eighth Circuit) enforced
   one; Judge Dyk's dissent would not have for a non-negotiated licence; no Ninth Circuit holding on
   the point was found. Settle: a lawyer's reading of Ninth Circuit and Washington contract law. Cost:
   a lawyer's hour or two. Avoidable by using routes (a) and (c).
3. **Whether HumanityOS supplies its software "in the course of a commercial activity"** for the EU
   product liability directive. Neither text settles it (the earlier finding records the same gap).
   Settle: an EU lawyer's opinion, or guidance from the Commission. Cost: a lawyer's hour; matters only
   if a person in the EU is ever harmed.
4. **Patents.** Yuandaxin claims more than 50 patents (Finding 2) and names none; copyright and
   contract exceptions do not touch patents (Directive Article 8). Settle: a freedom-to-operate search
   by a patent lawyer, worth its thousands of dollars only if a holder ever writes. A lawyer would need
   the device families supported and the countries distributed in.
5. **Chinese contract law and Article 17.** Whether a licence can take away the Article 17 study
   right. Settle: a Chinese lawyer, or a dated finding from Chinese primary sources. Cost: unknown;
   matters only if the maker sued in China.
6. **The EU database right over another project's whole device list.** Copying a substantial part of
   a project's device table could touch the EU's separate database right, which no source here
   covered. Settle: a dated finding on Directive 96/9/EC. Avoidable by writing each device file from
   facts, one device at a time, in our own layout.
7. **Names.** Whether a device file may name "SOLAKAKA E9 Pro". The test for naming another's product
   is quoted in [`2026-10-19-games-page-art-stats-and-links.md`](2026-10-19-games-page-art-stats-and-links.md)
   (New Kids); it was not re-researched here. Settle: nothing new needed unless a maker objects; no
   logos either way.
8. **US circumvention exemptions.** If a device ever does lock its settings, the Librarian of
   Congress's current exemptions (37 CFR 201.40) were not read. Settle: a fresh finding at that time.

## Sources I could not reach

- https://eur-lex.europa.eu/ (every page, `robots.txt` included): HTTP 202 with an automated-client
  challenge ("x-amzn-waf-action: challenge"), so nothing on the host was read. Hoped for: the directive
  and *SAS Institute* from EUR-Lex itself; both were read from the EU Publications Office instead.
- https://law.justia.com/ (its `robots.txt` is behind a Cloudflare challenge, HTTP 403): case texts;
  read from OpenJurist, Public.Resource.Org and the courts instead.
- https://www.courtlistener.com/ and https://static.case.law/: their `robots.txt` reads "User-agent: *"
  "Disallow: /", so neither was used.
- https://openjurist.org/49/f3d/807 and https://openjurist.org/763/f3d/1171: HTTP 502. *Lotus* was
  read from Public.Resource.Org and *Nguyen* from the Ninth Circuit instead.
- https://uscode.house.gov/view.xhtml?req=granuleid:USC-prelim-title17-section1201&num=0&edition=prelim
  (17 U.S.C. 1201): HTTP 404; Cornell LII's copy was read instead.
- https://solakaka.com/products/solakaka-e9-pro-mouse: HTTP 429 (rate limited) twice. Hoped for: any
  software terms or warranty wording on the product page.
- The Windows installers `E9PRO_Mouse_Full_V2.2.10.exe` and `E9PRO_Mouse_V2.2.9.rar` on Shopify's file
  server: not downloaded (a program download needs the operator's yes); the copy already installed was
  read instead (Finding 6). Hoped for: the installer's licence page, if any.
- *Oracle America, Inc. v. Google Inc.*, 750 F.3d 1339 (Fed. Cir. 2014): not read; its holding is known
  here only from the Supreme Court's description (Finding 10).
- https://gitlab.com/ (OpenRGB's home): one request was made to its programming interface before its
  `robots.txt` was read, and that file disallows `/api/v*`; the answer was not relied on, and
  OpenRGB's licence was read from its GitHub mirror instead (Finding 25).

## What it means for this project

**Certain (from the quotations above):**

- None of the E9 Pro's settings page, its script, Solakaka's terms, its driver centre, its FAQ or the
  installed Windows app states a licence, a term of use or a ban on reverse engineering. Solakaka's
  terms govern only solakaka.com.
- The settings page's script is the maker's code with no licence: copying it needs permission that
  nobody has given. The open-source libraries bundled in it carry MIT notices.
- US law excludes methods of operation from copyright; two federal appeals courts have treated
  operating commands (*Lotus*) and device command codes (*Mitel*) as unprotected, by different
  routes; the Supreme Court has not decided whether interfaces are copyrightable.
- EU and UK law give a lawful user the right to observe, study and test a program while running it,
  and void any contract term against it; the Court of Justice holds data file formats unprotected.
- US courts have enforced clicked licences that forbid reverse engineering, including against traffic
  logging (*Davidson*).
- Reverse engineering a lawfully held product is a lawful way to learn a trade secret in the US and
  the EU, except where an EU contract says otherwise.
- The FSF says GPL-2.0-only code cannot be copied into a GPLv3 or AGPLv3 program; GPL-2.0-or-later,
  LGPL and MIT code can, each on its own terms. The project's `data/` folder is CC0.
- 17 U.S.C. 1201 reaches only measures that control access; its interoperability exemption failed in
  *Davidson*; the Ninth Circuit declined to require a link to infringement (*MDY*), where the Federal
  Circuit requires one (*Chamberlain*).
- The AGPL's disclaimers yield to "applicable law"; the EU product liability directive cannot be
  contracted out of and excludes free software supplied outside a commercial activity.

**Judgement calls (mine, to be weighed, not facts):**

- **Use route (a) first.** For the E9 Pro, learning the format from the public settings page is the
  cleanest route on every source read: nothing is agreed to, nothing is decompiled (the script is
  minified JavaScript but still source text, delivered to every visitor's browser and run there,
  not object code; UK section 50B speaks only of "a low level language"), and the format is, on the
  sources, a method of operation. Reading it while the page runs is the observing and studying that
  EU Article 5(3) and UK section 50BA protect. A format any visitor's browser receives is also hard to
  call a trade secret.
- **Take the format, never the code.** Write each device file in our own words and layout: command
  numbers, field meanings, lengths, the checksum rule and its range limits. Write the code that sends
  them from scratch in `src/`. Never paste functions, tables or strings from the maker's script, the
  maker's app or another project.
- **Route (b) only after reading the licence.** Before recording the maker's Windows app, read
  whatever licence it showed. Where none forbids it, or for people in the EU and the UK, recording is
  on firm ground. Where a US licence forbids reverse engineering and the person clicked it, prefer
  routes (a) and (c).
- **Route (c): facts from anyone, code from compatible licences only, and nothing into `data/` but
  facts.** Read each file's own licence line (OpenRGB, OpenRazer and Solaar are GPL-2.0-or-later;
  some Linux HID drivers are GPL-2.0-only). Taking a fact (this command number sets the polling rate)
  needs no permission; taking code needs a compatible licence, its notices, and the code goes in
  `src/` under the AGPL, never in CC0 `data/`. A device file should still name where its facts came
  from, as a record, so a challenged file can be traced and corrected.
- **Publishing as CC0 data is consistent with all of this** when the files hold only facts arranged
  by us. People who share device files over federation should be told the same rule in plain words:
  write what the device does, do not paste anyone's code.
- **Encryption is a hard stop.** If a device ever needs encryption, a signature or a challenge
  defeated to change its settings, stop and research again before writing anything (1201, the
  *Chamberlain* and *MDY* split, the current exemptions).
- **Safety carries more weight than the disclaimer.** A careful write pipeline (read first, back up,
  write only commands the device file lists, within its ranges, read back) is the real protection; the
  AGPL's sections 15 and 16 may not hold everywhere. Never write firmware. Say plainly on screen that
  HumanityOS is not the maker's software, that it uses the maker's private commands as the project
  understood them, and that the maker's warranty may not cover damage those commands cause.
- **Radio settings stay out** of device files until researched (Finding 29).
- These calls feed [`../../design/hardware-customization.md`](../../design/hardware-customization.md);
  where that design and this finding disagree, the design is the one to correct.

**I am not a lawyer, and this is not legal advice.** It records what the named sources said on 13
December 2026, so a later reader can tell whether the world changed or we misread it.
