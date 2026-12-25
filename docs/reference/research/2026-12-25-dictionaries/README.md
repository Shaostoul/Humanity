# Open data for one dictionary inside the app (read 2026-12-25)

**Research date: 2026-12-25.** Every figure was read that day from the publisher's page unless marked
"not confirmed". No dump or dataset was downloaded; file sizes are the publisher's listing or a HEAD
request. 40 single word pages on kaikki.org were read to measure an entry.

## The question

One dictionary in the app: a person picks languages, sees the size, downloads, and pressing any word
shows a card offline. Which open data may fill it? Languages, in order: English (en), Spanish (es),
Hindi (hi), French (fr), Portuguese of Brazil (pt), Indonesian (id), Bengali (bn), Russian (ru),
Arabic (ar), Urdu (ur), Japanese (ja), German (de), Filipino/Tagalog (tl), Ilocano (ilo), Chinese (zh).

## What was read, and what was not

Read: [kaikki.org](https://kaikki.org/dictionary/) and its [raw downloads](https://kaikki.org/dictionary/rawdata.html),
[Wiktionary copyrights](https://en.wiktionary.org/wiki/Wiktionary:Copyrights), [FreeDict](https://freedict.org/documentation/)
and its [list](https://freedict.org/freedict-database.json), [WikDict](https://www.wikdict.com/page/about),
Tatoeba ([terms](https://tatoeba.org/en/terms_of_use), [downloads](https://tatoeba.org/en/downloads),
[counts](https://tatoeba.org/en/stats/sentences_by_language)), [OMW](https://omwn.org/omw1.html) and its
license files, Wikimedia Commons, [Wikidata lexeme counts](https://www.wikidata.org/wiki/Wikidata:Lexicographical_data/Statistics/Counts_of_various_things_by_language),
and the pages linked in the tables.

| Not read | Why |
|---|---|
| edrdg.org (JMdict's publisher), openmoji.org, newgeneralservicelist.com (basic word list) | robots.txt refuses Claude agents. OpenMoji's license was read from its GitHub repository instead |
| Leipzig Corpora (frequency lists) | The server did not answer |
| ARASAAC terms page | It needs a script to show; its terms come from a search result of that page |
| License inside each FreeDict file | It is in the dictionary file itself, which was not downloaded |
| CMUdict terms, Basic English list, NZSL and ASL video terms | Not found or not confirmed |

## Main source: Wiktionary as kaikki.org offers it

License: "available under the same licenses as Wiktionary - both CC-BY-SA and GFDL" (Wiktionary names
CC BY-SA 4.0). Each entry can carry meanings, examples, IPA, audio links, inflected forms, etymology,
rhymes and (English entries) translations.

English edition: words defined **in English**. Size is the unpacked JSONL file for that language.

| Language | Words | Senses | Size |
|---|---|---|---|
| English | 1,396,111 | 1,795,048 | 3.2 GB |
| Spanish | 775,464 | 879,175 | 1.0 GB |
| Hindi | 36,106 | 58,698 | 161 MB |
| French | 391,323 | 460,826 | 566 MB |
| Portuguese (not split by country) | 425,855 | 527,775 | 582 MB |
| Indonesian | 35,407 | 57,372 | 67 MB |
| Bengali | 10,101 | 16,050 | 39 MB |
| Russian | 428,275 | 493,243 | 905 MB |
| Arabic | 177,029 | 256,920 | 828 MB |
| Urdu | 9,244 | 18,106 | 37 MB |
| Japanese | 175,524 | 237,987 | 370 MB |
| German | 353,033 | 634,188 | 1.0 GB |
| Tagalog | 34,331 | 57,063 | 146 MB |
| Ilocano | 1,606 | 2,029 | 2.7 MB |
| Chinese | 308,751 | 392,965 | 1.1 GB |

Other editions give meanings **in the person's own language**. Counts are senses.

| Edition | Own words | English words | Some others of ours | Download, compressed / not |
|---|---|---|---|---|
| Spanish | 1,039,996 | 35,375 (18,402 words) | fr 11,402, pt 8,409, de 5,799 | 98 MB / 1.1 GB |
| French | 2,661,512 | 225,658 | de 2.2 M, pt 398,255, es 259,381 | 703 MB / 6.4 GB |
| Portuguese | 568,633 | 25,322 | es 13,538, ja 12,792 | 36 MB / 342 MB |
| Russian | 587,764 | 105,391 | de 119,894, es 21,540, hi 7,695, bn 2,432 | 295 MB / 2.5 GB |
| Japanese | 205,088 | 106,956 | zh 59,914, es 24,904 | 62 MB / 427 MB |
| German | 3,248,340 | 80,148 | es 9,462, ur 2,788 | 296 MB / 2.9 GB |
| Chinese | 312,687 (more under other headings) | 127,646 (both scripts) | es 293,636 (both), hi 4,790, tl 2,522 | 224 MB / 1.9 GB |
| Indonesian | 79,818 | 901 | very little | 2.8 MB / 30 MB |

kaikki offers no Hindi, Bengali, Arabic, Urdu, Tagalog or Ilocano edition. Simple English Wiktionary
(74,200 senses, 4.5 MB / 36 MB) is the best found "simpler word" source. The whole English edition is
2.9 GB compressed, and it is what we would cut our own packs from, not what a person downloads.

## Other sources

"May ship" means a changed extract beside an AGPL app. **BY** = credit. **SA** = our changed data file
stays under the same license, with no added restriction.

| Source | Our languages (items) | Meaning in | Examples / sound | License, quoted | May ship? |
|---|---|---|---|---|---|
| [FreeDict](https://freedict.org/freedict-database.json), pairs with English (headwords) | en to es 68,800 (3.7 MB), de 460,315, ar 87,424, ru 64,670, ja 40,269, hi 25,642, zh 19,345, id 16,798, pt 15,766, fr 8,799; de to en 517,534, ja 173,747, ar 52,996, ru 42,779, pt 10,661, fr 8,505, es only 4,502 ("too small"). No bn, ur, tl, ilo | the other language of the pair | no | "Each dictionary has separate licencing terms"; "majority ... licenced under GPL" | Per file. GPL: keep separate, link the source. WikDict ones: SA |
| [WikDict](https://www.wikdict.com/page/about) (feeds FreeDict's 2026 pairs) | as above | pair | no | "Creative Commons Attribution-ShareAlike License" | Yes, BY and SA |
| [Open English WordNet](https://github.com/globalwordnet/english-wordnet/blob/main/LICENSE.md) | en | English; synonyms, opposites | some | "Creative Commons Attribution 4.0 International License" plus Princeton's | Yes, credit both |
| [Open Multilingual Wordnet](https://omwn.org/omw1.html) (words) | en 148,730, es 36,681, fr 55,373, pt 54,071, id 36,954, ar 17,785, ja 91,964, zh 61,533. No hi, bn, ru, ur, de, tl, ilo | concepts linked across languages | few | **Mixed, one each**: es CC BY 3.0; fr CeCILL-C; pt and ar CC BY-SA 3.0; id MIT; en, ja, zh WordNet-style "for any purpose and without fee" | Yes; keep one file per wordnet. CeCILL-C needs its own notice |
| [OdeNet](https://github.com/hdaSprachtechnologie/odenet) | de (count not read) | German | no | "Attribution-ShareAlike 4.0" | Yes, BY and SA |
| [RuWordNet](https://ruwordnet.ru/en) | ru | Russian | no | Same page says "non-commercial use" and also CC BY-SA 4.0 | No, until they say which |
| [IndoWordNet](https://www.cfilt.iitb.ac.in/indowordnet/) | hi, bn, ur among 18 | those | no | No license on the page. Not confirmed | No |
| [Tatoeba](https://tatoeba.org/en/stats/sentences_by_language) (sentences / recordings) | en 2,052,605 / 850,274; es 447,634 / 119,428; hi 16,485; fr 741,051 / 9,833; pt 446,646 / 20,957; id 28,584 / 1,754; bn 15,885; ru 1,248,239 / 10,652; ar 69,146 / 483; ur 2,852; ja 249,308 / 6,332; de 790,359 / 32,938; tl 79,778; ilo 2,474; zh 89,655 / 5,826 | linked translations | sentences and audio | "released under CC BY 2.0 FR"; part CC0. Audio: "chosen by the contributor"; empty field "you may not reuse" | Text yes, BY. Audio only file by file |
| [Lingua Libre on Commons](https://commons.wikimedia.org/wiki/Category:Lingua_Libre_pronunciation-spa) (word recordings) | en 112,488; es 19,215; hi 3,431; fr 439,880; pt 10,098; id 7,104; bn 68,272; ru 34,482; ar 13,812; ur 490; ja 7,616; de 26,364; tl 3,703; zh 4,096; **ilo none** | sound only | sample files 91 to 155 KB | **Per file**: seen "CC0 1.0" and "Attribution-Share Alike 4.0" | Yes, keep each file's credit and license; drop any NC |
| [CC-CEDICT](https://www.mdbg.net/chinese/dictionary?page=cc-cedict) | zh 125,660 entries | English, with pinyin | no | "Attribution-ShareAlike 4.0" | Yes, BY and SA |
| JMdict | ja | English and some others | some | **Not read** (site refuses us). Third parties say CC BY-SA 4.0, other-language glosses owned separately | Not confirmed |
| [Wikidata lexemes](https://www.wikidata.org/wiki/Wikidata:Lexicographical_data/Statistics/Counts_of_various_things_by_language) (lexemes) | de 242,016; en 125,502; ru 102,430; ar 85,934; pt 80,518; es 68,386; ja 40,497; fr 31,559; id 20,887; bn 11,860; hi+ur 2,765; tl 163; ilo 62; zh 58 | few senses (es 23,952, tl 161) | little | "Creative Commons CC0" | Yes, nothing required. Good for forms (de 2 M, es 726,529) |
| [PanLex](https://www.panlex.org/license/) | very many | words only | no | "Attribution-NonCommercial-ShareAlike" | **No** |

## Most used words

| List | Covers | License, quoted | Verdict |
|---|---|---|---|
| [FrequencyWords](https://github.com/hermitdave/FrequencyWords) (film subtitles) | 50,000-word lists for en, es, fr, pt, id, bn, ru, ar, de, zh. Only small full lists for hi (438 KB), ja (403 KB), ur (121 KB), tl (114 KB). No ilo | "CC-by-sa-4.0 for content" | Yes, BY and SA. First choice |
| [wordfreq](https://github.com/rspeer/wordfreq) | all but ilo | data "Creative Commons Attribution-ShareAlike 4.0", with further terms for Google Books, SUBTLEX and Twitter parts | Yes with all the credits; mixed, and frozen at about 2021 |

## The card's other parts

| Part | Open data | License and limits |
|---|---|---|
| Inflected forms | kaikki forms; [UniMorph](https://unimorph.github.io/) (forms: en 115,523, es 382,955, fr 367,732, de 179,339, pt 303,996, ru 473,481, ar 140,003, hi 54,438, id 27,714, ur 12,572, bn 4,443, tl 2,912; no ja, zh, ilo) | CC BY-SA (UniMorph 3.0) |
| IPA | kaikki; [ipa-dict](https://github.com/open-dict-data/ipa-dict) (en, es, fr, de, ar, ja, zh, Malay/Indonesian) | ipa-dict code MIT, **data mixes** CC BY, BY-SA and GPL sources |
| Simpler word | Simple English Wiktionary. Other languages: **none found** | CC BY-SA |
| Pictures | [Mulberry](https://github.com/straight-street/mulberry-symbols/blob/master/LICENSE.txt); [OpenMoji](https://github.com/hfg-gmuend/openmoji/blob/master/LICENSE.txt); picture names from [Unicode CLDR](https://www.unicode.org/license.txt) (all ours but ilo); Commons | Mulberry and OpenMoji CC BY-SA 4.0; CLDR "free of charge" under Unicode License v3; Commons per file. [ARASAAC](https://arasaac.org/terms-of-use) is non-commercial: **not usable** |
| Sayings | kaikki proverb entries; Wikiquote | CC BY-SA. Not counted |
| Emergency phrases | [Wikivoyage phrasebooks](https://en.wikivoyage.org/wiki/Phrasebooks) (ilo and bn "usable"; tl, ur, id "guide"); [TICO-19](https://tico-19.github.io/) 3,071 COVID sentences in ar, bn, zh, fr, hi, id, pt-BR, ru, es, tl, ur | Wikivoyage CC BY-SA; TICO-19 "Creative Commons CC0". [MedlinePlus](https://medlineplus.gov/about/using/usingcontent/) is mixed: only its US government text is free. No checked, general health phrase set found |
| Sign language video | **No good set.** [India's ISLRTC](https://islrtc.nic.in/website-policies): reproduce only "after taking proper permission" | Ask first; other countries not confirmed |
| Etymology, rhymes | kaikki (mostly from the English edition); rhymes can also be worked out from IPA | CC BY-SA |

## What we would have to do

1. Ship each source as its own data file with its license and credit; never pour GPL, CC BY-SA and
   CeCILL-C text into one file.
2. Publish our cut files under CC BY-SA 4.0 (where the source is), say that we changed them, link the
   source, and put no lock or added terms on them. The AGPL covers the code; it need not cover the data.
3. An "About this dictionary" screen listing every source; each recording carries its speaker's credit.
4. Refuse every NC source (PanLex, ARASAAC).

## First step: English to Spanish and back, about 5,000 words each way

Use: (a) which words: FrequencyWords `en` and `es`; (b) Spanish words explained in English: the English
edition's Spanish entries; (c) English words explained in Spanish: the Spanish edition's English
entries, then the English entries' Spanish translations; (d) gaps: FreeDict `eng-spa`; (e) sentences:
Tatoeba `spa-eng` pairs; (f) simpler English: Simple Wiktionary; (g) sound: Lingua Libre, a separate pack.

Size. 20 words per language (10 very common, 10 less) were read and cut to what a card shows: IPA,
forms, up to 8 meanings with one example each, translations, 300 characters of origin. Average bytes,
plain and gzipped: Spanish 1,373 / 359; English 2,982 / 975 (raw entries: 16,921 and 151,296).

| Part | Sum | Downloaded | On disk, unpacked |
|---|---|---|---|
| Spanish cards | 5,000 x 1,373 B (359) | 1.8 MB | 6.9 MB |
| English cards | 5,000 x 2,982 B (975) | 4.9 MB | 14.9 MB |
| Sentences, 2 pairs a word | 10,000 x 2 x (12 + 14 B, from 25.0 MB / 2,052,605 and 6.4 MB / 447,634) | 0.5 MB | about 1.5 MB (assumes 3 times) |
| **Text total** | | **about 7 MB** | **about 23 MB** |
| Sound, optional | 10,000 x about 100 KB | about 1 GB as published | the same; re-encoding was not measured |

This is an estimate from a small hand-picked sample, and the Spanish-edition half was not measured
separately. Sound coverage of the chosen words is unknown (Spanish has 19,215 recordings).

## Poorly served, plainly

| Language | What is missing |
|---|---|
| **Ilocano** | 1,606 Wiktionary words, no FreeDict, no wordnet, no frequency list, no recordings, 2,474 sentences, 62 lexemes. Only the Wikivoyage phrasebook is useful. We would have to build it with speakers |
| **Urdu** | 9,244 words, no own edition, no FreeDict, no open wordnet found, 490 recordings, 2,852 sentences, a tiny frequency list |
| **Bengali** | 10,101 words, no own edition, no FreeDict, no open wordnet found; recordings are plentiful (68,272) |
| **Filipino/Tagalog** | 34,331 words but meanings in English only, no FreeDict, FilWordNet (13,539 words) with no license found, 3,703 recordings |
| Also thin | Hindi (no own edition, FreeDict pair marked "low quality"); Indonesian (own edition is good for its own words, only 901 English) |

How many English entries carry translations **into** Urdu, Bengali, Tagalog or Ilocano was not
counted, and that decides the English-to-them direction. Count it from the dump before promising it.

## What follows

Decide the pack format with a source and license field per item, build the English and Spanish packs
above, and count translations per language in the same pass. Before Japanese, have a person read
JMdict's license at its publisher.
