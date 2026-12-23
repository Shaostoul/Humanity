# Common problems when an app is put into Chinese: the published guidance, and what we missed (read 2026-12-22)

**Research date: 2026-12-22** (Pacific). Each page below was read that day. What it says is in our own
words; the pages themselves are linked. The rules that came of it are in
`data/i18n/translating/zh-terms.json` (`rules` and `voice`), and the way a translation is made is
[words-i18n.md](../../../design/words-i18n.md), section 9.

## The question

HumanityOS has been in Simplified Chinese since 2026-12-21. Advice given to the operator was to tell
the translator who the reader is, where a line sits in the app and in what tone, and to look up the
problems other projects already know about. Which of those did we have?

## What was read

| Source | What it is |
|---|---|
| [W3C, Requirements for Chinese Text Layout](https://www.w3.org/TR/clreq/) (the version of [4 November 2026](https://www.w3.org/TR/2026/DNOTE-clreq-20261104/), a draft note) | How Chinese is set on a page: where a row may end, which marks stay together, spacing, fonts |
| [W3C, Working with composite messages](https://www.w3.org/International/articles/composite-messages/) | What goes wrong when a program joins pieces of a sentence |
| [Mozilla, Simplified Chinese style guide](https://mozilla-l10n.github.io/styleguides/zh-CN/), [its guide for support articles](https://mozilla-l10n.github.io/styleguides/zh-CN/sumo.html), [the general guide](https://mozilla-l10n.github.io/styleguides/mozilla_general/) | Punctuation (China's national standard GB/T 15834), digits, spacing, buttons that start with a verb |
| [Sailfish OS, Chinese (Simplified) style guide](https://docs.sailfishos.org/Develop/L10n/Style_Guides/Chinese_(Simplified)) | Wording: who does what, which filler words to leave out, empty pages |

Not read: Proton's guide (the page would not open) and Microsoft's (a PDF we did not download).

## What we already did

Counted over all 22,570 short lines and 16,431 longer ones, not sampled: full-width punctuation
beside Chinese characters, the six-dot ellipsis, curly quotation marks, no space before % or °, a
space between Chinese and Latin letters, 你 throughout and never 您, no doubled punctuation. The desktop
app draws Chinese with a font made for the simplified forms and shows no missing characters.

## What we missed, and what was done

| What the guidance says | What we found | Done |
|---|---|---|
| An opening quotation mark or bracket never ends a row; a name's dot (·) and a slash never start one (W3C 6.1.1, the "basic" set, the one it recommends) | The desktop app did both: 请先打开“设置” could wrap right after the “. 21 bad rows in four test sentences | Fixed in the copy of epaint we carry (`vendor/README.md`, "Chinese row ends"), with a test over every width. The website was right: browsers do this themselves |
| Say which kind of Chinese a page is in, so a device picks the right letter shapes (W3C 4.1: the same code point is drawn differently in different regions) | The website said `zh`, which names neither | It now says `zh-Hans`, from the language file's own `meta.tag` |
| Give the translator context: what each line is, where it shows, what fills a placeholder (W3C, composite messages) | A batch gave a number, a key and the English | Each line of a batch now says what it is and which file shows it, worked out from the code (`scripts/lib/word-places.js`) |
| Keep one voice, and suit it to the place | Our rules named the reader and the wording, not the mood | `data/i18n/translating/areas.json`: who reads each part of the app and in what mood. `voice` in the terms file says how that mood is made in Chinese |
| Say who does it; leave out 被, 将, 进行, a needless 一个, strings of 的 and repeated pronouns (Sailfish) | The translation mostly did so, by its translators' ear; no rule said it | Written into `rules` |
| A condition comes before what depends on it; digits with units; a quotation inside a quotation takes ‘ ’; 《 》 for titles (Mozilla, GB/T 15834, W3C) | The same | Written into `rules` |
| A sentence joined from pieces may have no good order in another language (W3C, composite messages) | About 140 lines are pieces of a longer line, nearly all measurements and lists. Each was read in place and reads well in Chinese | A batch marks them as pieces. The rule: when no Chinese order works, the English is changed, never the Chinese bent |
| Have someone else read it in place, with the mood in hand | A second reader went over the story, quest and first-run words (992 lines and sections) and corrected 195: mostly English word order, crew who all sounded alike, and 选 where one makes up a name (取). One line was wrong: it promised that nobody can ban you, where the English says a server can | Corrected. The Chinese of the 226 other lines that had changed together with their English was compared with it again, and none was wrong |
| Text must fit its box | On the website, no page of 48 was wider than the screen at phone or desktop width. In the desktop app 24 of 101 pictures of its pages were read, and none had a word cut off that should not be. The metals of the website's example home were still in English | Those are translated |
| A space between Chinese and Latin letters or numbers, none between Chinese and Chinese (the rule above, where a line is filled in) | A translator cannot know what will fill a placeholder, so the desktop app's pages in Chinese showed "12 月 21 日 到期" and "下一船6 天后到". A few labels there still had the English colon | The space now follows the value, in both apps; the labels take the language's own colon |

## Where we differ, on purpose

- Sailfish sets half-width punctuation in places. We follow the national standard and Mozilla:
  full-width beside Chinese.
- Sailfish also advises on naming places and peoples that governments disagree about. That is a
  question of the project's position, not of wording, so it is the operator's and was not taken over.
- W3C describes hanging punctuation and squeezing full-width marks at a row's end. Those are
  refinements for books; our text engine does neither, and no row is wrong without them.
- W3C's stricter sets also forbid a slash at a row's end and a dash at its start. It recommends the
  basic one, which is what we do.
