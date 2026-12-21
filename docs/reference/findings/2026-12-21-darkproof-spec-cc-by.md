# May HumanityOS implement DarkProof's wire format and keep its test vectors, now that the spec is CC BY 4.0?

**Researched 2026-12-21** (every source below was read on 21 December 2026, Pacific time, unless it
says it was carried from an earlier finding; each carries its own date).

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** What it says the project should do is marked as a judgement
call.

## The question

May HumanityOS (code AGPL-3.0-or-later, Library and docs CC BY-SA 4.0, `data/` CC0) implement the
DarkProof wire format and copy its test vectors into the repository, now that DarkProof has put its
`spec/` folder under CC BY 4.0, and on what terms?

## Short answer

- **Yes to both.** DarkProof's `spec/README.md` licenses "Everything in this folder" under CC BY
  4.0 and says in so many words: "You may implement, copy and change it, also in software under
  another licence." The `LICENSE` beside it is the unaltered CC BY 4.0 legal code (finding 1).
- **Implementing the format needs no licence at all** in the United States: copyright does not
  reach "any idea, procedure, process, system, method of operation" (17 U.S.C. 102(b)), and the
  Copyright Office says the copyright in a description gives no right "to prevent others from
  employing the system" (finding 7). The licence matters when DarkProof's own words or files are
  copied: the spec's text, the vector file as published (comments, selection and layout included),
  the two programs.
- **The licence covers all seven files, the two programs included** ("Everything in this folder"),
  with three limits: the Swift program builds only with a file outside the folder, which has no
  licence; the Python program's voice mode reads a file outside the folder too; and the emoji list
  FORMAT.md reproduces is Matrix's, under Apache-2.0, not CC BY (findings 2 and 3).
- **The terms (CC BY 4.0 section 3(a)):** credit "DarkProof" with a link to https://darkproof.app or
  to the project, keep the "© 2026 DarkProof" notice, name and link the licence, point to its
  disclaimer of warranties, link the material, and say what was changed (finding 4). The exact text
  to use is under "What it means for this project". A lapse ends the licence until it is put right,
  automatically restored if cured within 30 days of finding out (section 6).
- **Where the vectors go:** beside the tests that read them, as a file that keeps its own licence
  (CC BY 4.0) inside the AGPL tree, with the licence text and a source note next to it, the pattern
  the NIST vectors and the NVIDIA models already follow. Not in `data/`, which is CC0 and ships with
  the app: a CC BY file there would need its own exception and its credit in every download
  (judgement, below).
- **No REUSE headers are needed.** Nothing in CC BY 4.0 or the AGPL asks for them, the repository
  does not use REUSE, and CC BY lets the notice be given "in any reasonable manner" (finding 9).
  `LICENSING.md`'s "Other people's work" row must then name the folder and its licence.
- **Not granted:** patents and the DarkProof name (CC BY 4.0 section 2(b)(2)), and any suggestion
  that DarkProof endorses HumanityOS (section 2(a)(6)).

## Findings

### 1. What DarkProof licensed, and when

- Source: the `spec/` folder of https://gitlab.com/darkproof-group/darkproof (tree page
  https://gitlab.com/darkproof-group/darkproof/-/tree/main/spec and each file's blob page, read in a
  browser pane because GitLab draws its file views with JavaScript). gitlab.com's robots.txt was
  read first: tree and blob pages are allowed; `/*/raw`, `/*/-/commit` and `/*/-/commits/` are
  disallowed for all agents, so neither the raw files nor the commit page were opened.
- The commit, as the tree page shows it: "Spec: the wire format and its test vectors are under CC BY
  4.0", commit `74fd1ff7aeb3dc085aca3a91b5a749be68034792`, authored by `DEV-ENT` on 2026-12-21 at
  10:03:15 PST. It changed `FORMAT.md`, `LICENSE` and `README.md`. The other four files were last
  changed earlier: `DESIGN-v0.6-groups.md` on 2026-11-13, `blackout-vectors.swift` on 2026-11-09,
  `make-reply-vectors.py` on 2026-11-23 and `test-vectors.txt` on 2026-12-07.
- `spec/README.md` (2026-12-21), its "Licence" section, quoted from its source text:
  - "Everything in this folder is © 2026 DarkProof and is licensed under
    [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/).
    The full text is in `LICENSE`."
  - "You may implement, copy and change it, also in software under another licence. Credit
    "DarkProof" with a link to https://darkproof.app or to this project."
  - "This licence covers this folder only. The apps and the website have no licence of their own
    yet. The emoji list named in `FORMAT.md` comes from the Matrix specification (Apache License
    2.0)."
- `spec/FORMAT.md` (2026-12-21), its fifth line: "This document and the other files in this folder
  are licensed under CC BY 4.0 (see `LICENSE` and `README.md` here)."
- `spec/LICENSE` (2026-12-21, 18.22 KiB): it begins "Attribution 4.0 International" and carries no
  copyright line of its own. Its text, with runs of white space made one space, has the SHA-256
  `1f5a529dc95849305307f0d6861169d8cae9e99807e4abcec68ef9ad19235652`, the same as Creative Commons'
  own `legalcode.txt` treated the same way (finding 4), and Creative Commons' file is 18,657 bytes
  (18.22 KiB). So it is the CC BY 4.0 legal code, unaltered. (A byte-for-byte hash of DarkProof's
  file could not be taken: the raw file is disallowed, see "Sources not reached".)
- The developer's own words, relayed by the operator from a private message the same day: "Build
  from it freely, just credit DarkProof." A private message is not a licence; the files above are.

### 2. The two programs and the vector file

- Source: the blob pages of the three files, read 2026-12-21 (dates of last change in finding 1).
- **`blackout-vectors.swift`** carries no licence or copyright line. Its header calls it an
  "Independent Swift implementation of the Blackout wire format (spec/FORMAT.md), used to generate
  test vectors". Its build line names a file outside the folder: "swiftc -O -o
  /tmp/bv/blackout-vectors /tmp/bv/main.swift ios/BlackoutCore/Sources/Scrypt/Scrypt.swift". The
  README's licence "covers this folder only", so that scrypt file is not licensed, and the program
  cannot be built from the licensed files alone.
- **`make-reply-vectors.py`** carries no licence or copyright line, imports only "hashlib, hmac, os,
  struct, sys", and calls itself "An independent implementation, written from the spec with Python's
  standard library only". One mode reaches outside the folder: "`voice-trim` reads one of the codec
  experiment's Apple-made fields (its SHA-256 is checked), by default from
  ios/BlackoutCore/Tests/voice".
- **`test-vectors.txt`** (268.57 KiB, 55 kinds of vector, such as `kdf`, `signed`, `message-key`,
  `hpke-psk`, `mlkem`, `checkin`, `vouch`, `ask`, `pluscode`) carries no notice of its own. It
  opens: "# Blackout wire format test vectors (spec/FORMAT.md). Generated by an independent
  Swift/CryptoKit implementation." Besides hexadecimal values it holds comment lines in prose and
  sample texts such as check-in strings.
- So "Everything in this folder" takes in both programs and the vectors. The negative part: the
  files the programs reach outside the folder are not licensed.

### 3. The parts of FORMAT.md that are someone else's

- Source: `spec/FORMAT.md` (2,321 lines, 190.26 KiB), read 2026-12-21.
- In "Group fingerprint": "Index → emoji and English name, from Matrix's SAS emoji list
  (matrix-org/matrix-spec, `data-definitions/sas-emoji.json`, Apache License 2.0), in its order",
  followed by the list itself. The README says the same (finding 1). Copying that list means
  following Apache-2.0, not CC BY. (Apache-2.0 can be combined into AGPL code; the 2026-11-20
  dependency finding sets out the ASF's own words on that.)
- FORMAT.md also names, without copying their code, Open Location Code ("Apache License 2.0") and
  MeshCore's `examples/companion_radio/MyMesh.cpp` (v1.18) as the source of its radio frame codes.

### 4. What CC BY 4.0 grants and asks

- Source: https://creativecommons.org/licenses/by/4.0/legalcode.txt (server Last-Modified 11
  September 2023; 18,657 bytes, SHA-256 `9ba9550ad48438d0836ddab3da480b3b69ffa0aac7b7878b5a0039e7ab429411`).
  creativecommons.org's robots.txt was read first: it bars nothing.
- Section 2(a)(1), the grant: "a worldwide, royalty-free, non-sublicensable, non-exclusive,
  irrevocable license to exercise the Licensed Rights in the Licensed Material to: a. reproduce and
  Share the Licensed Material, in whole or in part; and b. produce, reproduce, and Share Adapted
  Material."
- Section 2(a)(2): "For the avoidance of doubt, where Exceptions and Limitations apply to Your use,
  this Public License does not apply, and You do not need to comply with its terms and conditions."
- Section 2(a)(5)(B): "You may not offer or impose any additional or different terms or conditions
  on, or apply any Effective Technological Measures to, the Licensed Material if doing so restricts
  exercise of the Licensed Rights by any recipient of the Licensed Material."
- Section 2(a)(6): "Nothing in this Public License constitutes or may be construed as permission to
  assert or imply that You are, or that Your use of the Licensed Material is, connected with, or
  sponsored, endorsed, or granted official status by, the Licensor or others designated to receive
  attribution as provided in Section 3(a)(1)(A)(i)."
- Section 2(b)(2): "Patent and trademark rights are not licensed under this Public License."
- Section 3(a)(1), when sharing the material, "including in modified form", You must: "retain the
  following if it is supplied by the Licensor with the Licensed Material: i. identification of the
  creator(s) of the Licensed Material and any others designated to receive attribution, in any
  reasonable manner requested by the Licensor (including by pseudonym if designated); ii. a
  copyright notice; iii. a notice that refers to this Public License; iv. a notice that refers to the
  disclaimer of warranties; v. a URI or hyperlink to the Licensed Material to the extent reasonably
  practicable;" then "b. indicate if You modified the Licensed Material and retain an indication of
  any previous modifications; and c. indicate the Licensed Material is licensed under this Public
  License, and include the text of, or the URI or hyperlink to, this Public License."
- Section 3(a)(2): "You may satisfy the conditions in Section 3(a)(1) in any reasonable manner based
  on the medium, means, and context in which You Share the Licensed Material. For example, it may be
  reasonable to satisfy the conditions by providing a URI or hyperlink to a resource that includes
  the required information."
- Section 3(a)(3): "If requested by the Licensor, You must remove any of the information required by
  Section 3(a)(1)(A) to the extent reasonably practicable."
- Section 3(a)(4): "If You Share Adapted Material You produce, the Adapter's License You apply must
  not prevent recipients of the Adapted Material from complying with this Public License."
- Section 4(c), for database rights (the EU's sui generis right, which a set of test vectors might
  attract): "You must comply with the conditions in Section 3(a) if You Share all or a substantial
  portion of the contents of the database."
- Section 6(a): "However, if You fail to comply with this Public License, then Your rights under
  this Public License terminate automatically." Section 6(b)(1): they reinstate "automatically as of
  the date the violation is cured, provided it is cured within 30 days of Your discovery of the
  violation".
- Section 8(a): "this Public License does not, and shall not be interpreted to, reduce, limit,
  restrict, or impose conditions on any use of the Licensed Material that could lawfully be made
  without permission under this Public License."
- The deed, https://creativecommons.org/licenses/by/4.0/ (server Last-Modified 17 December 2026),
  "Notices": "You do not have to comply with the license for elements of the material in the public
  domain or where your use is permitted by an applicable exception or limitation."
- Creative Commons' FAQ, https://creativecommons.org/faq/ (server Last-Modified 12 June 2026), "How
  do I properly attribute material offered under a Creative Commons license?": "Additionally, you
  must retain a copyright notice, a link to the license (or to the deed), a license notice, a notice
  about the disclaimer of warranties, and a URI if reasonable." And: "It is not necessary to note
  trivial alterations, such as correcting a typo or changing a font size."

### 5. CC BY on software, and GPL compatibility: the FSF and Creative Commons disagree

- The FSF: https://www.gnu.org/licenses/license-list.html#ccby (page footer "Updated: $Date:
  2026/04/22 06:55:32 $"). gnu.org's robots.txt was read first: nothing under `/licenses/` is barred
  (it asks a 4-second crawl delay). "This is a non-copyleft free license that is good for art and
  entertainment works, and educational works. It is compatible with all versions of the GNU GPL;
  however, like all CC licenses, it should not be used on software." (The 2026-11-20 dependency
  finding could not read this page, HTTP 429; it read today.)
- Creative Commons: the FAQ above, "Can I apply a Creative Commons license to software?": "We
  recommend against using Creative Commons licenses for software." And: "Additionally, our licenses
  are currently not compatible with the major software licenses, so it would be difficult to
  integrate CC-licensed work with other free software."
- Neither names the AGPL. The two statements disagree on whether CC BY fits with the GPL family;
  they agree that CC licences are a poor fit for software. Which carries more weight is a
  judgement (below).

### 6. The AGPL's own words on separate works and on attribution terms

- Source: the repository's root `LICENSE`, the AGPL-3.0 text copied byte for byte from
  https://www.gnu.org/licenses/agpl-3.0.txt on 2026-11-14 (see
  [`2026-11-14-licence-change.md`](2026-11-14-licence-change.md), finding 1); read 2026-12-21.
- Section 5, last paragraph: "A compilation of a covered work with other separate and independent
  works, which are not by their nature extensions of the covered work, and which are not combined
  with it such as to form a larger program, in or on a volume of a storage or distribution medium,
  is called an "aggregate" if the compilation and its resulting copyright are not used to limit the
  access or legal rights of the compilation's users beyond what the individual works permit.
  Inclusion of a covered work in an aggregate does not cause this License to apply to the other
  parts of the aggregate."
- Section 7, terms that may be added for material added to a covered work: "b) Requiring
  preservation of specified reasonable legal notices or author attributions in that material or in
  the Appropriate Legal Notices displayed by works containing it; or". And its last paragraph: "If
  you add terms to a covered work in accord with this section, you must place, in the relevant
  source files, a statement of the additional terms that apply to those files, or a notice
  indicating where to find the applicable terms."

### 7. Implementing a protocol from its description: the idea and expression line

- Source: 17 U.S.C. 102, United States Code, 2024 Edition, on govinfo,
  https://www.govinfo.gov/content/pkg/USCODE-2024-title17/html/USCODE-2024-title17-chap1-sec102.htm
  (server Last-Modified 24 September 2025; enacted by Pub. L. 94-553, 1976, amended 1990).
  govinfo.gov's robots.txt was read first: `/content/pkg/` is not barred.
  - 102(a): "Copyright protection subsists, in accordance with this title, in original works of
    authorship fixed in any tangible medium of expression".
  - 102(b): "In no case does copyright protection for an original work of authorship extend to any
    idea, procedure, process, system, method of operation, concept, principle, or discovery,
    regardless of the form in which it is described, explained, illustrated, or embodied in such
    work."
- Source: U.S. Copyright Office, Circular 33, "Works Not Protected by Copyright",
  https://www.copyright.gov/circs/circ33.pdf ("REVISED: 03/2021"). copyright.gov has no robots.txt
  (HTTP 404).
  - "However, copyright protection will extend only to the original expression in that work and not
    to the underlying idea, methods, or systems described or explained."
  - Its example: "The copyright in the book prevents others from copying or distributing the text
    and illustrations describing the author’s system as expressed in the book, but it does not give
    the author the right to prevent others from employing the system or from using any procedures,
    processes, or methods described in the book."
  - Its own limit: "This circular is intended as an overview of works not protected by copyright.
    The authoritative source for U.S. copyright law is the Copyright Act".
- Carried from [`2026-12-13-device-settings-formats.md`](2026-12-13-device-settings-formats.md)
  (read 2026-12-13, not re-read), where each is quoted with its source:
  - *Lotus v. Borland*, 49 F.3d 807 (1st Cir. 1995): "We think that "method of operation," as that
    term is used in Sec. 102(b), refers to the means by which a person operates something, whether it
    be a car, a food processor, or a computer." The same opinion keeps the code protected: "Thus the
    Lotus 1-2-3 code is not a uncopyrightable "method of operation.""
  - *Mitel v. Iqtel*, 124 F.3d 1366 (10th Cir. 1997), a device's command codes: "The doctrines of
    originality and scenes a faire render Mitel's command codes unprotected by copyright."
  - *Google v. Oracle*, 593 U.S. 1 (2021): "we assume, for argument's sake, that the material was
    copyrightable." The Supreme Court did not decide whether an interface is protected.
  - EU, Directive 2009/24/EC Article 1(2): "Ideas and principles which underlie any element of a
    computer program, including those which underlie its interfaces, are not protected by copyright
    under this Directive."

### 8. Test vectors as facts

- Carried from the same 2026-12-13 finding (finding 12 there; read 2026-12-13, not re-read):
  *Feist v. Rural*, 499 U.S. 340 (1991): "The first is that facts are not copyrightable; the other,
  that compilations of facts generally are." And: "This inevitably means that the copyright in a
  factual compilation is thin. Notwithstanding a valid copyright, a subsequent compiler remains free
  to use the facts contained in another's publication to aid in preparing a competing work, so long
  as the competing work does not feature the same selection and arrangement."
- What the file holds (finding 2): mostly inputs and the outputs a defined computation gives for
  them, plus prose comments, sample texts and a chosen selection and order. No source read today
  rules on test vectors as such.

### 9. REUSE: what it is, and that nothing here requires it

- Source: REUSE Specification, Version 3.3, "2024-11-14", https://reuse.software/spec-3.3/ (server
  Last-Modified 18 November 2026; the site's footer: "Copyright © 2026 Free Software Foundation
  Europe e.V."). reuse.software has no robots.txt (HTTP 404).
  - "Each Covered File MUST have Licensing Information associated with it." The ways it lists are
    comment headers (recommended), a `REUSE.toml` file, or the deprecated DEP5 file.
  - "For Uncommentable Files, the comment header that declares the file’s Licensing Information MUST
    be in an adjacent text file of the same name with the additional extension .license".
  - "A Project MUST include a License File for every license under which Covered Files are
    licensed." and "Each License File MUST be placed in the LICENSES/ directory in the root of the
    Project."
- The repository, checked 2026-12-21: no `REUSE.toml`, no `.reuse/`, no `LICENSES/` folder, and no
  file outside `vendor/` and `web/shared/vendor/` carrying `SPDX-FileCopyrightText`. Licences are
  mapped by folder in [`LICENSING.md`](../../../LICENSING.md), with a licence file and a source note
  beside other people's files (`scripts/tests/fixtures/acvp/NOTICE.md` for NIST's vectors;
  `LICENSE.txt` and `SOURCE.md` in each NVIDIA model folder, with a section in
  [`LICENSES.md`](../../../LICENSES.md)).
- Negative finding: neither CC BY 4.0 (finding 4) nor the AGPL (finding 6) mentions REUSE, SPDX
  headers or a `LICENSES/` folder. REUSE is a voluntary convention.

### 10. What the repository's own licence map says about `tests/` and `data/`

- Source: [`LICENSING.md`](../../../LICENSING.md), read 2026-12-21.
- Code: "Everything not named in a row below: `src/`, `crates/`, `web/`, ... `tests/`, ..." under
  "**GNU Affero General Public License, version 3 or any later version**".
- Plain data: "`data/` (except `data/library/`, and the fonts in `data/fonts/`, which are other
  people's work, below)" under "**CC0 1.0 Universal**".
- Other people's work: "Files that carry their own licence: map data, star catalogues, 3D models,
  recordings, fonts, ..." under "**Their own licence**, never ours", pointing to `LICENSES.md`,
  `CREDITS.md` and "the licence file beside each one".
- The NIST vectors in `scripts/tests/fixtures/acvp/` are credited only by their `NOTICE.md`;
  neither `LICENSING.md` nor `LICENSES.md` names them (checked 2026-12-21).

## What is NOT true, written down so it is not argued again

- **The licence does not reach DarkProof's apps or website.** "This licence covers this folder
  only." The Android, iPhone and desktop code stays unlicensed and may be read for ideas, never
  copied (as the 2026-12-20 research note says).
- **Copies taken before 2026-12-21 were not licensed when taken.** The licence came with commit
  `74fd1ff7`; take any copy from that commit or later and record which.
- **CC BY gives no patent licence and no right to the DarkProof name** (section 2(b)(2)). It is not
  a promise that the format is free of other people's patents.
- **Credit is not endorsement.** Naming DarkProof as the source must not suggest DarkProof backs
  HumanityOS (section 2(a)(6)).
- **A CC BY file does not become AGPL or CC0 by being copied in.** The copy stays CC BY 4.0, and no
  term may be added that restricts its recipients (section 2(a)(5)(B)). Our own changes to it may
  carry our licence, as long as recipients can still comply with CC BY (section 3(a)(4)).
- **The Matrix emoji list is not CC BY.** It is Apache-2.0 (finding 3).
- **REUSE headers are not a legal requirement** (finding 9).

## What is still unknown, and what would settle it

- **Who "DarkProof" is as a legal person, and whether it holds every right it licensed.** The
  notice says "© 2026 DarkProof"; the 2026-12-20 research found no named person or company behind
  it, and commits are by the handle `DEV-ENT`. For implementing the format this does not matter (no
  licence is needed, finding 7); for the copied vectors a defect would fall on the licensor first.
  Settled by asking DarkProof to confirm in writing who holds the copyright in `spec/` (free).
- **Patents.** No patent search was made. The format is built from published, standard primitives
  (scrypt, AES-256-GCM, HPKE, ECDSA P-256, ML-KEM-768, HMAC and HKDF), but its own constructions
  (blurred header times, per-sender trees of message keys) were not checked. Settled cheaply by
  asking DarkProof whether it holds or has applied for any patent on the format (free), fully only by
  a patent attorney's search (paid).
- **Using the name for interoperability** ("works with DarkProof radios"): trademark is not licensed
  and nominative use was not researched. Settled by asking DarkProof (free) or by a trademark finding
  of its own.
- **Whether CC BY 4.0 material may be combined into an AGPL program**, given finding 5's
  disagreement. It matters only if CC BY text is ever compiled into the program; kept as separate
  test files it does not. Settled by the FSF's licensing team (licensing@fsf.org, free) if it ever
  arises.
- **Law outside the United States and the EU** on implementing a described format: not read.
  Settled by a finding per country if a radio feature ships there; CC BY's grant covers copying
  either way.
- **The Swift program's missing scrypt file** (finding 2): settled by asking DarkProof to bring that
  file under the folder's licence, or by building with any scrypt that follows RFC 7914. It does not
  affect HumanityOS, which would write its own implementation in Rust.

## Sources not reached

- https://gitlab.com/darkproof-group/darkproof/-/commit/74fd1ff7aeb3dc085aca3a91b5a749be68034792 :
  not fetched, because gitlab.com's robots.txt disallows `/*/-/commit` for all agents. Wanted: the
  commit's diff. Its title, full hash, author handle and time were read from the tree page instead.
- The raw files (`https://gitlab.com/darkproof-group/darkproof/-/raw/main/spec/...`): disallowed
  (`/*/raw`). Wanted: byte-exact SHA-256 sums of DarkProof's files; the LICENSE was compared after
  white space was normalised instead (finding 1).
- `spec/DESIGN-v0.6-groups.md`: not read; nothing in the licence question turns on it.
- The Copyright Office's Compendium, chapter 300, section 313.3, which Circular 33 summarises: not
  fetched.
- The developer's message: private, relayed by the operator; the licence rests on the published
  files, not on it.

## What it means for this project

**Certain (from the sources):**

- HumanityOS may implement the DarkProof wire format in its own AGPL code. The licence says so
  ("You may implement, copy and change it, also in software under another licence"), and in the
  United States the format as a method needs no permission (17 U.S.C. 102(b), Circular 33). Code we
  write from the description is ours, under our licence.
- HumanityOS may copy `test-vectors.txt` (and the rest of `spec/`) into its repository under CC BY
  4.0, on section 3(a)'s conditions: creator credited as DarkProof asks, "© 2026 DarkProof" kept, the
  licence named with its text or link, a pointer to the disclaimer of warranties, a link to the
  material, and changes stated. The copy stays CC BY 4.0.
- Copying or adapting FORMAT.md's wording (into the Library, the docs or code comments) is sharing
  the licensed material and needs the same credit. CC BY-SA 4.0 docs may carry it: our adaptation's
  licence only must not stop recipients complying with CC BY (section 3(a)(4)).
- If the Matrix emoji list is copied, Apache-2.0's terms apply to it.
- Neither DarkProof's name nor any patent comes with the licence.

**Judgement calls (the operator's to confirm):**

- **Where the vectors live: beside the tests that read them, never in `data/`.** For example
  `tests/fixtures/darkproof/` (planned) for Rust tests, following `scripts/tests/fixtures/acvp/`.
  The folder holds `test-vectors.txt` exactly as published, `LICENSE` (the CC BY 4.0 legal code
  copied byte for byte from creativecommons.org), and `SOURCE.md` with the credit below, the commit,
  the date it was taken, the file's SHA-256 and any change. Test fixtures do not ship with the app, so
  no credit is owed on the app's screens for them. `data/` is CC0 and ships beside the exe: a CC BY
  file there would need its own line in `LICENSING.md`'s Plain data row (as the fonts have) and its
  credit carried into every download, for no gain.
- **Copy the file unchanged, or say exactly what changed.** If only some kinds are kept (only the
  check-in vectors, say), `SOURCE.md` says so and when, as the NIST copy does.
- **The credit to use** (in `SOURCE.md`, and in `LICENSES.md`):

  > `test-vectors.txt` is from the DarkProof spec by **DarkProof** (https://darkproof.app),
  > © 2026 DarkProof, https://gitlab.com/darkproof-group/darkproof/-/tree/main/spec at commit
  > `74fd1ff7aeb3dc085aca3a91b5a749be68034792`, licensed under **CC BY 4.0**
  > (https://creativecommons.org/licenses/by/4.0/; full text in `LICENSE` beside it). It is provided
  > as is, without warranties (CC BY 4.0, section 5). Not modified.

  When a change is made, "Not modified." becomes "Modified by HumanityOS on <date>: <what changed>."
- **In code written from FORMAT.md,** a one-line comment at the top of the module, though the
  method itself needs none: "Implements the DarkProof wire format (spec/FORMAT.md, © 2026 DarkProof,
  https://darkproof.app, CC BY 4.0, https://creativecommons.org/licenses/by/4.0/)." It is the
  credit the developer asked for, and it becomes required the moment FORMAT.md's wording is copied
  into the comments. If a radio feature ships, a line on the Credits page ("Radio message format:
  DarkProof, https://darkproof.app, CC BY 4.0") is a courtesy, not a duty.
- **What `LICENSING.md` must then say:** in the "Other people's work" row, after the vendored code,
  something like "the DarkProof wire-format test vectors (`tests/fixtures/darkproof/`: CC BY 4.0,
  credit "DarkProof", https://darkproof.app)", and `LICENSES.md` a short section like the NVIDIA
  one: what the files are, the credit, the licence, and that they stay CC BY 4.0 inside the AGPL
  tree. Not added today, because no vector file is in the repository yet; the same change that
  copies the files adds those lines.
- **No REUSE.** A per-file SPDX header would mean editing DarkProof's file (a change to declare) and
  a repository-wide `LICENSES/` folder this project does not have; the licence-file-and-source-note
  pattern already meets section 3(a)(2) (Keep It Stupid Simple).
- **Which of finding 5's sources weighs more:** the FSF's, for this question. Its entry names CC BY
  4.0 and the GPL specifically, the FSF writes the GPL family, and the AGPL's section 7(b) is the
  route by which an attribution requirement can sit inside a GPL-family work. Creative Commons'
  sentence covers all its licences at once and reads as advice to licensors. Keeping the vectors as
  separate files (an "aggregate", AGPL section 5) means the project never has to rely on either.
- **Side note:** the NIST vectors' folder is credited by its `NOTICE.md` alone. Naming it in
  `LICENSING.md`'s "Other people's work" row, when the DarkProof line is added, would make the map
  complete.

**This is not legal advice, and nobody who wrote it is a lawyer.** It records what the sources said
on 2026-12-21, for a person to weigh.
