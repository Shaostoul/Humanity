# Languages: translating the app together, a language game, and a dictionary

**Status (2026-12-25): a plan. None of it is built.** Asked for by the operator that day: "Could we add
a translator minigame to the HOS?", then "a full minigame for
learning/translating/speech/conversation/anything language related", then "a full fledged dictionary"
with a "thesaurus and whatever else you think we can/should".
**Builds on:** the words files and their check ([words-i18n.md](words-i18n.md)), the Library's
Dictionary and its Define words ([library-catalog.md](library-catalog.md), `src/gui/glossary.rs`),
voice messages ([voice-messages.md](voice-messages.md)), voice rooms
([calls-and-voice-rooms.md](calls-and-voice-rooms.md)), downloads a person chooses
([downloadable-packs.md](downloadable-packs.md)), signed objects
([storage-architecture.md](storage-architecture.md)), blocking and the protected setup
([blocking-and-safe-mode.md](blocking-and-safe-mode.md)).
**Research:** [dictionaries](../reference/research/2026-12-25-dictionaries/README.md),
[language projects](../reference/research/2026-12-25-language-projects/README.md).

## 1. What it is for

A person should be able to use HumanityOS in the language they speak at home, learn another one a few
minutes at a time, and look up any word without a connection. Three things do that, on one set of
**cards**:

- **Translate together:** people who speak a language put the app into it, on a phone, without files.
- **The language game:** learn, translate, speak, talk. Rounds of ten cards, about two minutes.
- **The Dictionary:** press a word, see what it means.

They feed each other. A line somebody translated is a card another person learns from; a card's words
open in the Dictionary; a word a small language adds to its own dictionary becomes a card.

## 2. Where it lives: no new page

| Part | Its place |
|---|---|
| Translate together, and correcting a line | The language choice (Settings, and the first run): "Help with this language" under the chosen one. It takes the place of "Correct a translation", which opens the Bugs page today |
| The game | The Library, beside the Dictionary: "Practise a language" |
| The Dictionary | The Library's Dictionary, as now, with more languages in it |
| Talk | A voice room or a chat, as now; the game only brings two people to one |

## 3. The card

One shape serves every part, so a card made for one works in all:

```
{ "id": "line:chat.send" | "word:water", "en": "Send", "own": "Enviar", "language": "es",
  "sound": <a recording's id, or none>, "picture": <a picture's id, or none>, "from": "app" | "dictionary" | "people" }
```

- **The app's own lines first.** The starter set ([words-i18n.md](words-i18n.md) section 11) is the
  course: water, fire, help, tomato, thank you. Its smallest part has 1,935 lines, 1,519 of them of
  twelve words or fewer, which is what fits a card.
- **The most useful words first.** The whole starter set uses about 3,100 different words; the 300 most
  frequent make up 73% of it and the first 1,000 make up 91%. That order is counted from our own
  files, so nobody's use of the app is measured for it.
- **Near misses** for "which one says the same" are translations of other lines that look alike and
  mean something else (almost empty, almost full). A script proposes them from the language file, and
  a language with no lines yet has none: it begins with typing.

## 4. Translate together

**One line, one box.** The page shows an English line, where it stands in the app (a button, a hint, on
which page), and a box for yours. It is kept on your device at once, and your app shows it at once.
Sending it to the others is a second step you can do later, or never. The most used words come first;
bars show how far chat, groups, voting and the market are. The same page shows a line that already has
a translation, with "Better words" beside it, for whoever corrects Spanish or Hindi.

**From one person's words to everybody's.** Your own line, then the one your people agreed on, then the
one shipped with the app, then English: the first there is wins. A line goes from yours to everybody's
when enough people who speak the language agree:

| The line | What it needs |
|---|---|
| Any other line | The person who wrote it and **two** more who say it means the same, nobody against (what Common Voice asks for its recordings) |
| Danger, medicine, money, consent, keys (`careful.json`) | Never by quick taps. Its own page with the whole English; **four** more people; one of them, who has seen only the translation, writes in English what it says, and the English and that are shown side by side to the rest |
| Somebody is against it | It waits. The person says what is wrong or writes a better line, and that one is asked about next. With two against, it is gone |

The numbers are data, and the people who look after a language can raise them.

**Who may agree.** A key costs nothing, so three keys are not three people, and no program can prove
that they are. What the app does about it, and says plainly: only accounts that this server has known
for a week count; two that joined by the same invitation on the same day count as one; an agreeing
person never sees who wrote the line or how many agreed until they have answered; and each language
has **keepers**, chosen by the people who speak it (a vote in their group), who can take a line back
with one press. Until a language has keepers, the server's admins do that.

**A wrong line comes off fast.** Everybody can report a line where they see it. A report on a careful
line puts the English back at once and asks people afterwards; on any other line, two reports do. The
line's history stays, with what was wrong.

**No machine writes for a small language.** Where the AI cannot be trusted with a language, the app says
so and offers no draft. Where a draft is by AI, the card says that too. The warning is real: the
Greenlandic Wikipedia was closed in 2025 after years of machine text that hardly any speaker was
there to mend, and one teenager who did not speak Scots wrote at least 20,000 articles of the Scots
one. So a language with few people stays marked "not checked" rather than being filled. One person
sends at most 200 lines a day, and a keeper can take back everything one person sent in one go.

**Signed, and nameless if you like.** Each line is signed with your key, so nobody can write in your
name; the name shown with it is off until you turn it on.

**Into the app for good.** The agreed lines of a server are read by its own users at once. For everybody
else they come with a release: a script fetches them, the same checks run on them as on every
translation (placeholders, marks, numbers), somebody looks them over, and they join
`data/i18n/<code>.json` with the names of those who wanted to be named.

## 5. The language game

A round is ten cards, one at a time, a tap or a swipe, and can stop at any card with nothing lost. No
clock, no lives, no streak to lose, no ranking. It says what you did ("You know 40 words about water")
and which part of the app you helped to fill. Nothing in it is ever about money.

1. **Learn.** Hear a line, or read it, and pick its meaning; once you know it, say or type it yourself.
   The app always asks before it shows. "Get it right and you see it after twice as long; miss it and it
   comes back soon": five boxes (1, 2, 4, 8 and 16 days, a small table in a data file), and a missed
   card returns in the same round. The answers are kept with their dates on your device and sent
   nowhere, so a better method (FSRS, open source in Rust and JavaScript) can take over later.
2. **Translate.** Section 4 on cards: pick the line that says the same (one good, two near misses, and
   "none of these"); say it your way; check somebody else's.
3. **Speak.** Hear somebody who grew up with the language say it, record yourself, and hear the two one
   after the other. You judge, or a friend you ask does, which helps more than listening alone. No model
   listens, and the app never says your sound was right. One that judges pronunciation may
   come later as a download somebody chooses, and nothing will need it.
4. **Talk.** Two people who each want the other's language, with a topic card to begin ("What did you eat
   today?"). Section 7.

**The other way round.** Whoever learns English takes the same cards from the other side, and so does
somebody who learns a small language from its own speakers.

**Recordings.** A voice belongs to the person who has it. Before the first recording the app says who
will hear it and lets them choose: only me (as it stays unless you choose otherwise), my group, or
everybody on this server. Deleting it takes it
off the server and out of the cards; a copy somebody already downloaded cannot be fetched back, and the
page says so before you record. The format is the voice messages' (12 kbit/s, so a word is about 3 KB).

**Without a connection** everything works except Talk and hearing something new: rounds, your own
lines and your recordings are kept, marked "will be sent", and go when a server is reached.

## 6. The Dictionary

**One Dictionary, in the Library.** A person chooses the languages they want and sees each one's size
first; it then works with no connection. The app's own 521 terms (`data/glossary.json`) stay as they are
and come first in a search. Pressing a word anywhere in chat or in a text opens its card. A language
is a download like the instrument packs: a file with its size, its checksum, where it came from and
its licence in plain words.

**The card fits one phone screen.** A part shows only where there is something to show, in this order,
chosen for a person with little time and a cheap phone:

| | Part | Why here |
|---|---|---|
| First | What it means, in the reader's language | The reason to press a word |
| | How it is said: a recording, else the letters for it | Most of what a learner lacks |
| | One example sentence, more on a press | Shows how it is used |
| | A simpler word to use instead | For a new reader, and for whoever writes for others |
| | Words that mean the same, and the opposite | The thesaurus |
| | Its forms: more than one, yesterday, tomorrow | |
| Then | A picture | Needs no reading; for the few thousand things that have one |
| | The word in the other languages downloaded | |
| | Sayings | |
| Later | Sign languages, as short films made with people who sign. Each country has its own, and they are languages, not spelled words | |
| | Where the word comes from; words that rhyme | |

**The emergency phrases** ship with every language, in the app itself and not as a download: help,
doctor, water, fire, I am allergic to, where does it hurt. About sixty lines, in large letters to hold
out to somebody, with a recording. A person who speaks the language reads them before they land; until
then the page says nobody has.

**A small language makes its own.** Where no dictionary has a language, the people who speak it can
begin one from a phone: a word, its meaning, a voice, a picture. It belongs to their group. It is
sealed like the group's messages, so a server cannot read it, until the group votes to share it, and
the group chooses under which terms. Some words may be meant for some people only; the group can keep
those back when it shares the rest. It can also take the whole of it back from the server, and is told
before sharing that copies others already have cannot be fetched.

**Where the words come from** (every source, count and licence line, and what could not be read: the
[report](../reference/research/2026-12-25-dictionaries/README.md)). Before the first file ships, its
licences get a dated finding of their own in `docs/reference/findings/`.

| Part of the card | Source | Licence | May we ship a changed extract? |
|---|---|---|---|
| Meaning, how it is said in letters, forms, sayings, origin, rhymes | Wiktionary, as kaikki.org cuts it up | CC BY-SA and GFDL | Yes: name the source, keep our cut file under the same licence, say we changed it |
| Example sentences | Tatoeba | CC BY 2.0 FR | Yes, with credit |
| The same and the opposite | Wiktionary; Open English WordNet; Open Multilingual Wordnet for Spanish, French, Portuguese, Indonesian, Arabic, Japanese, Chinese | CC BY 4.0 for the English one; each other one its own | Yes, one file for each |
| Gaps between two languages | FreeDict and WikDict | GPL or CC BY-SA, file by file | Yes, kept in files of their own |
| A recording | Lingua Libre, on Wikimedia Commons | Each recording its own | Those that allow it, each with its speaker's name |
| A simpler word | Simple English Wiktionary | CC BY-SA | Yes. In other languages we found nothing |
| A picture | Mulberry, OpenMoji | CC BY-SA 4.0 | Yes |
| Which words are used most | FrequencyWords (film subtitles); our own files for the app's words | CC BY-SA 4.0 | Yes |
| Emergency phrases | Written by us, read by speakers; Wikivoyage's phrasebooks as a help | CC BY-SA | Yes |

Not for us: PanLex and ARASAAC, whose licences forbid commercial use, a limit we cannot pass on to
people who use an open project. No good open data at all: sign languages, simpler words outside
English, a checked set of health phrases.

**How well each language is served:**

| | Languages | What a person gets |
|---|---|---|
| Well | Spanish, French, Portuguese, Russian, Japanese, German, Chinese | Meanings in their own language, sentences, recordings |
| Partly | Indonesian, Arabic, Hindi | Many words, some explained only in English |
| Poorly | Bengali (10,101 words), Urdu (9,244), Filipino (34,331) | Explained only in English; Urdu has 490 recordings |
| Hardly at all | Ilocano (1,606 words, no recordings) | It has to be made with its speakers, as "A small language makes its own" above says |

**The first file: English to Spanish and back,** the 5,000 most used words each way: about 7 MB to
download and 23 MB on disk, worked out from a sample of twenty words a language. Recordings are a
download of their own. As published they would be about 1 GB; made as small as our voice messages, about
2 to 3 KB a word, they would be some 20 to 30 MB, which is still to be tried by ear.

## 7. Talking with somebody new

This is the part that can hurt somebody, so it comes last and starts small.

- **First with people you already have:** friends, groups, and the voice room of a language on your
  server, where others are present. That needs no matching at all.
- **Then matching, only if both say yes.** You say which languages you speak and want, and when. What
  the other sees is that and a topic, never a name, a place or an age. Both say yes, or nothing happens
  and neither is told who said no.
- **Writing first.** A voice room opens when both press for it. No pictures, files or links between two
  matched people, and the warnings under messages count them as strangers.
- **Block and Report stay on the screen**, one press each, and the other person is never told who
  reported them. It is for practising, not for dating, and its first line says so. Leaving ends it; neither can find the other
  again unless both add each other as friends.
- **Nothing is recorded**, by the server or by the app, and the page says that the other person could
  still record with something else.
- **Children.** Child protection bodies agree on what goes wrong: a stranger asks for pictures or
  personal details, or to move somewhere nobody watches. Being matched both ways does not protect a
  child. The app cannot know anybody's age and says so. With the protected setup on, matching is
  not there and cannot be turned on without the PIN. A server's owner can switch matching off for the
  whole server, and it is off until they switch it on.

## 8. Aboard the ship

- **Signs** in the town show the language you learn beneath your own, once you turn it on.
- **Crew members** greet you in it and wait for an answer in either; they say only lines that speakers
  have agreed on.
- **A language table** on the town square: a table with a sign, where people who learn the same language
  sit down and talk with whoever comes. That is Talk in the open, with others around.
- **Point at a thing** and see its name in that language (the Dictionary's card).

These are the same cards. Nothing about languages is locked behind the game, or the game behind them.

## 9. What it asks of a server

| What | How much |
|---|---|
| Lines and answers | Signed objects of three kinds: a line, a round of answers, a line taken back. A signature and its key are about 5 KB, so **a round of ten answers is signed once**, never each card. A language's smallest part, answered by three people, is about 600 rounds: some 4 MB |
| What is agreed | One small file a language, worked out by the server when an answer comes in and fetched when it changed. Every app can work it out again from the signed objects |
| Recordings | About 3 KB a word. A thousand words said by two people: 6 MB. They count as the person's files, under the server's limits |
| Dictionaries | Nothing: they come from the project's downloads, about 7 MB for a pair |
| Talk | A list of who wants to practise, in memory only, gone when they leave. The voice room is the one there is |

The server keeps no score, no history of who learns what, and no record of who talked with whom.

## 10. Rungs

Each works by itself and is checked before the next begins.

1. **Your own words, on your own device.** "Help with this language" under the language choice: the
   English line, where it stands, a box, the smallest part of the starter set in the order of use, the
   bars. Your app shows them at once. A button makes one file of them to send to us. *It asks nothing
   of the server, serves a village with one phone, and corrects Spanish as well.* **This is the smallest
   first step.**
2. **English to Spanish and back:** the first dictionary to download, the few thousand most used words,
   and pressing a word in chat.
3. **Learn,** on the cards of rungs 1 and 2, with words coming back.
4. **Agreeing:** lines go to the server, others check them, keepers, reports, the careful page.
5. **The emergency phrases** in every language there is, and the rest of the word card.
6. **Speak:** recordings, who hears them, deleting them.
7. **A dictionary of one's own,** kept by a group.
8. **Talk** in groups and at the language table; the ship's signs and greetings.
9. **Matching** two people, off until a server's owner turns it on.
10. **Later:** sign languages made with people who sign; a model that judges pronunciation, as a download.

## 11. Rules that must stay true

- No money, no ranking, no score for speed, no streak to lose.
- A careful line is never settled by quick taps.
- A line anybody reads can be reported where it stands and taken back.
- Nothing about what a person learns leaves their device.
- A recording says who hears it before it is made, and can be deleted.
- No AI draft for a language the AI cannot be trusted with, and every AI draft says it is one.
- It all works without a connection, except hearing and talking to others.

## 12. What other projects taught us (read 2026-12-25)

| What | From |
|---|---|
| Two people besides the author, two against and it is out | Common Voice (Mozilla's open collection of voices) |
| Checks by a script before anybody is asked; newcomers limited; everything by one person can be undone | Weblate, translatewiki.net |
| Say what is wrong first, change it after; leave a correct line alone | Tatoeba |
| Asking again after the first success is what makes a word stay; reading it again adds little | Karpicke and Roediger, 2008 |
| Short rounds on different days stay longer | Kim and Webb, 2022 |
| A broken streak keeps people away, and some learn less once they chase points and ranks (forum posts and 15 interviews, no experiment) | Silverman and Barasch, 2022; arXiv 2203.16175 |
| A voice once shared cannot really be taken back | Common Voice, Lingua Libre |
| The people who speak a language decide what of it is public | Living Dictionaries, Local Contexts |

Nothing says that recording and comparing oneself works without anybody answering, and nothing says it
does not: rung 6 finds out. We can use FSRS (`rs-fsrs` and `ts-fsrs`, MIT). We take no code from the
others. All sources and what could not be read: the
[report](../reference/research/2026-12-25-language-projects/README.md).

## 13. Open questions for the operator

1. Two more people for an ordinary line and four for a careful one: enough, or more?
2. May a group keep its dictionary to itself for good? The plan says yes.
3. Matching strangers (rung 9): build it, or stay with groups and the language table?
