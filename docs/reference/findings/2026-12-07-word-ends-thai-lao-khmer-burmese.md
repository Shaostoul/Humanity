# Where may the desktop app get the word ends that wrap Thai, Lao, Khmer and Burmese lines?

**Researched: 2026-12-07.** Not legal advice: this was written by developers reading primary
sources, not by lawyers.

**The question.** Thai, Lao, Khmer and Burmese are written without spaces between words, so a line
may only be wrapped where a word list or a model says a word ends. May HumanityOS use ICU4X's
`icu_segmenter` (its word-list data or its LSTM model) or the word lists in egui pull request
#8836 for that, and on what conditions?

## The short answer

- **We use `icu_segmenter` 2.4.0 with its word-list ("dictionary") data**, inside the vendored
  text layout (`vendor/epaint`, the "Word ends" patch in `vendor/README.md`). Both `icu_segmenter`
  and its data crate are licensed **Unicode-3.0** (crates.io's licence field and the repository's
  licence file), which allows use, copying and distribution "without restriction" provided the
  copyright and permission notice travel with the copies or in their documentation.
  `THIRD-PARTY-NOTICES.txt` carries it, as for the other ICU4X packages the app already links.
- **Two of the four word lists carry their own terms.** ICU built its Lao list from Brian Eugene
  Wilson and Robert Martin Campbell's list and its Burmese list from LeRoy Benjamin Sharon's, both
  under BSD-style terms that ask a binary distribution to "reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation". ICU4X's data crate
  ships only the Unicode licence, so to be safe `LICENSES.md` reproduces both notices exactly, and
  the Credits row names them. The Thai and Khmer lists are IBM's and Unicode's, under the Unicode
  terms already carried.
- **Not the LSTM model.** ICU4X's own documentation calls it "a machine learning model", and the
  house rule is that no AI model ships inside the app (CLAUDE.md, "AI is optional, never required",
  2026-11-09). The word lists are deterministic, and ICU4X says the dictionary model "is faster
  than the LSTM model but requires more data": about 1 MB in the program (ICU4X's own count, finding 3), and
  space is not scarce for real data (operator, 2026-11-09).
- **Not PR #8836's lists.** They are the same ICU word lists, kept as 4.36 MB of text and searched
  by longest match, in a pull request that is still open and unmerged. `icu_segmenter` uses the same
  data, compressed, with the Unicode line-breaking rules around it, maintained by the Unicode
  Consortium.

## Findings

### 1. ICU4X's licence

- **Source:** <https://github.com/unicode-org/icu4x/blob/main/LICENSE>, read 2026-12-07. Last
  changed by commit `2ce9e5acaa84d34caf06665623c751705d2abf35`, 2024-02-26, "chore: update SPDX and
  copyright year (#4632)". The same text is the data crate's licence file at the `icu@2.4.0` tag
  (`provider/data/segmenter/LICENSE`).
- **The grant:** "Permission is hereby granted, free of charge, to any person obtaining a copy of
  data files and any associated documentation (the \"Data Files\") or software and any associated
  documentation (the \"Software\") to deal in the Data Files or Software without restriction,
  including without limitation the rights to use, copy, modify, merge, publish, distribute, and/or
  sell copies of the Data Files or Software, and to permit persons to whom the Data Files or
  Software are furnished to do so, provided that either (a) this copyright and permission notice
  appear with all copies of the Data Files or Software, or (b) this copyright and permission notice
  appear in associated Documentation."
- **Its last line:** "SPDX-License-Identifier: Unicode-3.0", followed by "Portions of ICU4X may
  have been adapted from ICU4C and/or ICU4J."

### 2. The packages' licence fields

- **Source:** crates.io's API, read 2026-12-07:
  <https://crates.io/api/v1/crates/icu_segmenter/2.4.0> and
  <https://crates.io/api/v1/crates/icu_segmenter_data/2.4.0>, both published 2026-10-22.
- **Both read:** `"license": "Unicode-3.0"`. So do `icu_locale_fallback` 2.4.0 and
  `icu_locale_data` 2.4.0, which the compiled data pulls in.

### 3. What the data is, and the two models

- **Source:** `provider/data/segmenter/README.md` at the `icu@2.4.0` tag of
  <https://github.com/unicode-org/icu4x>, read 2026-12-07: "This data was generated with CLDR
  version 49.0.0, Unicode version 18.0.0, and LSTM segmenter version v0.1.0."
- **The word lists the line breaker uses:** `segmenter_dictionary_extended_v2.rs.data` at the same
  tag holds four entries, `burmesedict`, `khmerdict`, `laodict` and `thaidict`, and says "1036109B
  for the actual data (4 unique structs)". The Chinese and Japanese list
  (`segmenter_dictionary_auto_v2`, 2,007,166 bytes) is not used by the line breaker, whose
  constructors name only "Khmer, Lao, Myanmar, and Thai".
- **The two models, in `components/segmenter/src/line.rs` at the same tag:** `new_lstm`: "The LSTM,
  or Long Term Short Memory, is a machine learning model. It is smaller than the full dictionary but
  more expensive during segmentation (inference)." `new_dictionary`: "The dictionary model uses a
  list of words to determine appropriate breakpoints. It is faster than the LSTM model but requires
  more data." `new_dictionary` needs only the `compiled_data` feature; `new_lstm` needs `lstm` too,
  and we leave `lstm` and `auto` off.

### 4. The word lists' own terms, as ICU carries them

- **Source:** ICU's licence file, <https://github.com/unicode-org/icu/blob/main/LICENSE>, read
  2026-12-07. Last changed by commit `0be8b4f8029a23027d5896aa6541679d941164c9`, 2026-08-28.
- **Lao Word Break Dictionary Data (laodict.txt):** "This file is derived from the above dictionary
  version of Nov 22, 2020", then "Copyright (C) 2013 Brian Eugene Wilson, Robert Martin Campbell.
  All rights reserved." and "Redistributions in binary form must reproduce the above copyright
  notice, this list of conditions and the following disclaimer in the documentation and/or other
  materials provided with the distribution."
- **Burmese Word Break Dictionary Data (burmesedict.txt):** "Copyright (c) 2013, LeRoy Benjamin
  Sharon" and "All rights reserved.", the same binary-redistribution condition, and "Neither the name
  Myanmar Karen Word Lists, nor the names of its contributors may be used to endorse or promote
  products derived from this software without specific prior written permission."
- **The Thai and Khmer lists** have no section of their own in that file. Their headers (as copied
  into PR #8836, finding 5) read "Copyright (C) 2016 and later: Unicode, Inc. and others." and
  "License & terms of use: http://www.unicode.org/copyright.html", with IBM's copyright (Thai:
  "Copyright (c) 2006-2015 International Business Machines Corporation, Apple Inc., and others.";
  Khmer: "Copyright (c) 2011-2015 International Business Machines Corporation and others.").

### 5. egui pull request #8836

- **Source:** <https://github.com/emilk/egui/pull/8836>, read 2026-12-07 through GitHub's API:
  "Full RTL support: native right-to-left layout and bidirectional text", state open, not merged,
  opened 2026-11-04, last updated 2026-11-13, head commit
  `c7a39e3e38ee234b33430a40800876ecf7c133af`.
- **Its word lists** (`crates/epaint/src/text/dictionaries/` at that commit): `thai.txt` 493,054
  bytes, `lao.txt` 673,894, `myanmar.txt` 1,164,408 and `khmer.txt` 2,031,114: 4,362,470 bytes of
  text. Each starts with ICU's header ("Copyright (C) 2016 and later: Unicode, Inc. and others."),
  and the Lao and Burmese ones carry the same BSD-style notices as finding 4: they are ICU's lists.

## What is still unknown, and what would settle it

- **Whether the Lao and Burmese terms still bind once the lists are compiled into ICU4X's
  compressed form.** ICU4X's data crate carries only the Unicode licence. We reproduce both notices
  anyway, which costs a few lines in `LICENSES.md`; a question to the ICU4X maintainers (an issue on
  their repository, free) would settle whether they consider the notices needed.
- **Whether word-list wrapping is good enough for each language.** Dictionary wrapping misses
  words not in the list (names, new words) and falls back to breaking between letters there. Native
  readers of each language would settle it; until then the test pins only that a line breaks at the
  word ends the list knows.

## Sources you could not reach

- <https://github.com/kanyawtech/myanmar-karen-word-lists>, the Burmese list's original project
  named in ICU's licence: GitHub answers "Not Found" (2026-12-07). We rely on the notice as ICU
  copied it (finding 4).
- <https://github.com/rober42539/lao-dictionary>, the Lao list's original project: the repository
  exists, but its `LICENSE.txt` was replaced on 2025-11-25 by a single line pointing to an unrelated
  web address (not followed). The terms we rely on are the ones ICU copied from the 2020 version
  (finding 4). Someone researching this again should not take that file's current text as the
  list's licence.

## What it means for this project

**Certain:**

- `icu_segmenter` and `icu_segmenter_data` 2.4.0 are Unicode-3.0; the condition is that the notice
  travels with the program or its documentation, which `THIRD-PARTY-NOTICES.txt` does
  (`just notices`).
- ICU's licence carries BSD-style notices for the Lao and Burmese lists; `LICENSES.md` now
  reproduces both, and neither name is used to endorse anything.
- The LSTM is, in ICU4X's own words, a machine learning model; the word lists are not.

**Judgement calls:**

- Choosing the word lists over the LSTM because of the AI rule. The LSTM is small (875,009 bytes of
  source data) and compiled in, not a download; one could argue a line breaker is not what the rule
  is about. We chose the reading that needs no argument: no learned model in the app at all.
- Using a dependency inside the vendored layout code instead of carrying PR #8836: the pull request
  is unmerged and does the same job with the same data less carefully.
