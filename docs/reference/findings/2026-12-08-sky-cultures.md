# Which cultures' constellations may HumanityOS show, under what terms, and with what care?

**Researched: 2026-12-08.** Not legal advice: this was written by a developer reading primary
sources, not by a lawyer. Nor is it cultural authority: where a culture's own people have said how
their sky knowledge may be shared, their word governs, not this file.

**The question.** Constellations differ by culture. Which openly licensed datasets of other
cultures' figures exist, under which licence is each, what is official at the IAU, and what do
Indigenous astronomers and the cultures' own guidelines say about sacred or restricted knowledge?

## The short answer

- **Stellarium's sky cultures are the main open source, and every culture carries its own
  licence.** The repository's rule: "Each sky culture should explicitely specify the authors and
  license for all text, lines, images and illustrations", "Ideally" CC BY-SA. Of the 39 cultures
  read on 2026-12-08: **23 are CC BY-SA** (usable with credit and share-alike), **10 are GNU GPL
  v2.0** (a software licence on data; avoid until a lawyer says how it sits beside our AGPL-3.0
  program), **4 Arabic cultures are CC BY-ND 4.0** (no changes allowed, and the extra permission
  is "granted to Stellarium Labs", not to us), and **2 are non-commercial: Kamilaroi
  ("CC BY-NC-ND 4.0") and Lokono ("CC-BY NC")**, each with a special permission for Stellarium
  only. The full table is in finding 1.
- **The IAU fixes names and boundaries, not stick figures.** The boundaries (Delporte, 1930) are
  official; figures are conventional. The IAU's charts, drawn with Sky & Telescope, are on
  Wikimedia Commons as **CC BY 3.0**, credit "IAU and Sky & Telescope magazine (Roger Sinnott &
  Rick Fienberg)".
- **A licence is not permission from the people.** Indigenous astronomers and knowledge keepers
  (Lee and ten others, International Planetarium Society proceedings, 2020) ask that the community
  "must give final approval for all content and delivery options", note that some knowledge is
  restricted to men, to women or to senior initiated elders (the celestial emu "may be public with
  some communities but deeply secret with others"), and that some stories have seasons: Diné
  (Navajo) winter stories are told "from late September to mid-March", and Ojibwe winter stories
  only "when there is snow on the ground".
- **Old myths are free; modern retellings and translations are not.** A translation is a
  derivative work with its own copyright (US Copyright Office). Facts (which stars, which names)
  are not protected. **Our lore text will be our own words**, citing where each fact came from,
  never copied from Stellarium's descriptions, a book or a website.

## Findings

### 1. Stellarium sky cultures, one licence each

- **Source:** <https://github.com/Stellarium/stellarium-skycultures> (README, read 2026-12-08, no
  date) and each culture's `description.md` under
  `https://raw.githubusercontent.com/Stellarium/stellarium-skycultures/master/<culture>/description.md`,
  read 2026-12-08 by a script that printed only each file's "License" section (no line data was
  downloaded). The culture list is the folders visible on the repository page that day; the page
  says "View all files", so more may exist.
- **The rule (README):** "Each sky culture should explicitely specify the authors and license for
  all text, lines, images and illustrations." "Ideally the license for text, lines and graphic
  content should be CC BY-SA" (continuing "or similar or more permissive"). The format is "the new
  format used for defining sky cultures in Stellarium Web Engine", "likely to evolve further".
- **Licence sections, quoted as written:**

| Culture folder | Licence section, verbatim |
|---|---|
| anutan | "CC BY-SA" |
| arabic_al-sufi | "Illustrations: Public domain" / "Text and data: CC BY-ND 4.0" / "Special permission is granted to Stellarium Labs to include the licensed material." |
| arabic_ancient | "CC BY-ND 4.0" plus the same Stellarium Labs permission |
| arabic_arabian_peninsula | "CC BY-ND 4.0" plus the same Stellarium Labs permission |
| arabic_lunar_stations | "CC BY-ND 4.0" plus the same Stellarium Labs permission |
| aztec | "GNU GPL v2.0" |
| belarusian | "Text and data: CC BY-SA" / "Illustrations: Free Art License" |
| blackfoot | "CC BY-SA" |
| boorong | "Data and illustrations: CC-BY SA" |
| bugis | "CC BY-SA" |
| chinese | "Su Song and Suzhou maps images: Public Domain" / "Text and line: CC BY-SA" |
| chinese_contemporary | "Text and data: CC BY-SA" / "Illustrations: Free Art License" |
| egyptian | "GNU GPL v2.0" |
| hawaiian_starlines | "CC BY-SA" |
| indian | "CC BY-SA" |
| inuit | "Text and data: GNU GPL v2.0" / "Illustrations: Free Art License" |
| japanese_moon_stations | "Text and data: CC BY-SA" / "Yasui's Map detail[4] used with authorisation from Steven Renshaw" |
| kamilaroi | "Text, lines and illustrations: CC BY-NC-ND 4.0" / "Special permission is granted to Stellarium developers to include the licensed material." |
| korean | "GNU GPL v2.0" |
| lokono | "CC-BY NC" / "Special permission is also granted to Stellarium Labs to include the licensed material in the mobile application Stellarium." |
| macedonian | "GNU GPL v2.0" |
| mandar | "CC BY-SA" |
| maori | "Text and lines: CC BY-SA" |
| mongolian | "CC BY-SA" |
| navajo | "GNU GPL v2.0" |
| norse | "CC BY-SA" |
| northern_andes | "GNU GPL v2.0" |
| romanian | "Text, lines and illustrations: CC BY-SA" |
| ruelle | "CC BY-SA" |
| sami | "CC BY-SA" |
| sardinian | "GNU GPL v2.0" |
| siberian | "CC BY-SA" |
| tongan | "CC BY-SA" |
| tukano | "Text, lines and illustrations: CC BY-SA" |
| tupi | "GNU GPL v2.0" |
| western | "Text and data: CC BY-SA" / "Illustrations: Free Art License" |
| western_SnT | "CC BY-SA 2.0" |
| western_hlad | "GNU GPL v2.0" |
| western_rey | "CC BY-SA" |

- **Counted:** CC BY-SA 23 (anutan, belarusian, blackfoot, boorong, bugis, chinese,
  chinese_contemporary, hawaiian_starlines, indian, japanese_moon_stations, mandar, maori,
  mongolian, norse, romanian, ruelle, sami, siberian, tongan, tukano, western, western_SnT,
  western_rey); GPL v2.0 10; CC BY-ND 4.0 4; non-commercial 2. Most CC BY-SA entries give no
  version number.
- **Three descriptions note their own limits.** western_rey: "Rey's work does not include
  figurative artwork, therefore this sky culture deliberately only comes with Rey's original stick
  figures." Lokono: contact with Europeans led "in particular to the disappearance of
  _medicine-men_, the traditional carriers of spiritual knowledge". Blackfoot: "The sources
  include many associated star stories (not transcribed here)".

### 2. What is official at the IAU

- **Source:** the IAU's own pages did not load (see below). The commit message of `a5e1a4ca0` in
  this repository (2026-09-15) records the position: "The IAU fixed the BOUNDARIES in 1930, not the
  stick figures". A search result quoting the IAU's history page: Delporte's boundaries "were
  approved by the IAU at its General Assembly at Leiden in 1928, and the results were published in
  1930 in Délimitation Scientifique des Constellations".
- **The IAU charts:** <https://commons.wikimedia.org/wiki/File:Orion_IAU.svg>, read 2026-12-08
  (uploaded 5 June 2011). Author: "IAU and Sky & Telescope magazine (Roger Sinnott & Rick
  Fienberg)"; source: the IAU's constellation pages; licence on Commons: Creative Commons
  Attribution 3.0 Unported. Stellarium's `western_SnT` culture carries the Sky & Telescope figures
  under "CC BY-SA 2.0".

### 3. IAU star names, including names from living cultures

- **Source:** <https://exopla.net/star-names/wgsn-guidelines/> (WGSN guidelines, dated "WGSN
  (December 2025)") and <https://iau.org/IAU/News/Ann2026/New-Star-Names-2026.aspx> ("Published on
  12 February 2026"), both read 2026-12-08.
- **Quotations:** IAU star names "may be used internationally along with, or instead of, the
  scientific designation, permanently and without restrictions." "Names must be non-offensive."
  On names from living cultures, "this section of the guidelines will be detailed and updated in
  2026." The announcement: "The working group is also conducting research into Indigenous naming
  traditions of the southern hemisphere", which "led to the intentional postponement of naming
  decisions where additional scholarly work is required." The guidelines page shows "© 2026 The
  Working Group on Star Names (WGSN) of the International Astronomical Union (IAU)" and no licence
  for the catalogue itself.

### 4. Indigenous astronomers' protocols

- **Source:** Lee, A. S., Maryboy, N., Begay, D., Buck, W., Catricheo, Y., Hamacher, D., Holbrook,
  J., Kimura, K., Knockwood, C., Painting, T. K. and Varguez, M., "Indigenous Astronomy: Best
  Practices and Protocols for Including Indigenous Astronomy in the Planetarium Setting",
  International Planetarium Society Conference Proceedings 2020, <https://arxiv.org/abs/2008.05266>
  (submitted 12 August 2020), full text read 2026-12-08. The authors include Indigenous knowledge
  keepers (Diné, Ininew, Mapuche, Māori, Mi'kmaw and others).
- **Their protocols (pages 8 to 11), quoted:**
  - "Ensure constant consultation with the relevant community/tribe who must give final approval
    for all content and delivery options".
  - "Ensure mutual benefits are in place for that community/tribe."
  - "Ensure Indigenous voices are centered".
  - "Many Aboriginal communities restrict certain knowledge to men, women, and/or senior initiated
    elders." "Knowledge about the celestial emu may be public with some communities but deeply
    secret with others."
  - "There may also be restrictions on showing images and names of people who have passed away".
  - Diné: "Generally speaking, one only tells these stories from late September to mid-March."
    "If the protocol is not followed, a planetarium can be severely criticized by local Navajos."
  - Ojibwe: "certain stories should be told only when there is snow on the ground."
  - "it is critical that Indigenous people are able to speak for and about Indigenous Knowledge".
  - "it is always important to acknowledge the source of information (whether it is song or story)
    as coming from credible knowledge holders."
  - The paper points to "the CARE principles for Indigenous data governance (Carrol et al. 2019)".

### 5. Copyright in myths, retellings and translations

- **Source:** <https://www.copyright.gov/help/faq/faq-protect.html>, read 2026-12-08 (no date).
  Quotation: "Copyright does not protect facts, ideas, systems, or methods of operation."
- **Source:** US Copyright Office, Circular 14, "Copyright in Derivative Works and Compilations",
  <https://www.copyright.gov/circs/circ14.pdf>, read 2026-12-08 ("reviewed: 07 / 2020").
  Quotations: "A derivative work is a work based on or derived from one or more already existing
  works. Common derivative works include translations". "The copyright in a derivative work covers
  only the additions, changes, or other new material appearing for the first time in the work."
  And: "the copyright in the derivative work will not extend to the public domain material, and
  the use of the public domain material in a derivative work will not prevent anyone else from
  using the same public domain work for another derivative work."

## What is still unknown, and what would settle it

- **Whether "GNU GPL v2.0" data may ship beside our AGPL-3.0 program.** GPL v2 without "or later"
  is not compatible with GPL v3-family code, and nobody has said how that applies to a data file
  read at run time. A question for a lawyer, or ask each culture's authors whether they would
  relicense it. Cost: an email per culture.
- **Whether converting a CC BY-ND culture's lines to our own file format is a "change".** If it
  is, ND forbids it. Ask the author (Khalid al-Ajaji for the Arabic cultures) for permission, or
  skip.
- **Which sky cultures exist beyond the 39 read.** Settled by listing the repository's folders by
  hand on GitHub.
- **Each living culture's current wishes.** Only the community can settle it. The starting points
  are the people and organisations each Stellarium description names as its sources (for
  Kamilaroi, the Australian Indigenous Astronomy group and the illustrator Ghillar Michael
  Anderson; for Hawaiian starlines, the Polynesian Voyaging Society), and for nations such as the
  Diné and Blackfoot, their education or cultural offices. Cost: time and relationships, not money.

## Sources you could not reach

- `https://www.iau.org/public/themes/constellations/`, `https://www.iau.org/Iau/Science/What-we-do/The-Constellations`,
  `https://iau.org/Iau/Science/What-we-do/The-Constellations.aspx`,
  `https://www.iau.org/static/public/constellations/page.html` (all 404) and
  `https://iauarchive.eso.org/public/themes/constellations/` (502), 2026-12-08. Hoped for: the
  IAU's own words on figures, boundaries and its charts' licence.
- `https://www.gida-global.org/care`: 404. Hoped for: the CARE principles' own wording.
- `http://www.ianridpath.com/startales/contents.html` (TLS handshake failure). Hoped for: the
  copyright notice on the best-known modern retelling of constellation myths, as a worked example
  of what we may not copy.

## What it means for this project

**Certain:**

- The 23 CC BY-SA Stellarium cultures may be shown, with credit to each culture's authors and
  share-alike on the files we build from them (the HYG arrangement).
- Kamilaroi and Lokono may not be used without permission (non-commercial, and their special
  permissions name Stellarium only). The four Arabic cultures may not be changed (ND), and their
  permission names Stellarium Labs only.
- Constellation boundaries and star identities are facts. Myths as told in antiquity are public
  domain; any modern translation or retelling is someone's copyright.

**Judgement call:**

- Rung one: our own western figures and the IAU boundaries, with lore written in our own words.
  Rung two: the CC BY-SA cultures drawn from historical records (Chinese, Norse, Ruelle, Rey,
  Belarusian, Romanian and similar). Rung three: living Indigenous cultures, only after writing to
  the people named as sources, and with features that respect them: a "names and figures only"
  mode, a story season (a Diné winter story offered only from late September to mid-March, said
  plainly on screen: "This story is told in winter"), each culture's own name for itself, and the
  knowledge holders credited by name where they wish.
- Say on screen why a culture is missing (the house rule on naming a law or a rule-holder's
  wish): "Not shown: its keepers asked that it be shared only with their permission", never a
  silent gap.

Not legal advice and not cultural authority: a developer's reading of primary sources, dated
2026-12-08.
