# Names in any alphabet: one alphabet a name, and no lookalikes

**Status: built 2026-12-22.** How a name is given, kept and changed is
[accounts-on-a-server.md](accounts-on-a-server.md) (2.2 and 2.7); this is what a name may be made of,
and when two names are the same. The rule: `crates/humanity-protocol/src/names.rs`, and its website
twin `web/shared/names.js`, held to one table of cases, `scripts/tests/fixtures/names-v1.json`. Why
these tables: [the comparison](../reference/research/2026-12-22-names-in-any-alphabet/README.md) and
[the licence](../reference/findings/2026-12-22-unicode-security-licence.md).

## 1. What was decided

The operator, 2026-12-22, to the recommendation "allow any language's letters, but not two alphabets
mixed in one name": **"I guess we'll do that."** Until then a name was A to Z, digits, `_` and `-`, so
nobody could go by a name written in Chinese, Arabic or Hindi. The old rule stood for a good reason,
which stays: nobody may pass as someone else with letters that only look the same. What a name *says*
is never checked: an offensive name is left alone (his standing decision).

## 2. The rule

A name is good when all of this holds. Each line has one refusal, said in plain words.

| | The rule | Refused as |
|---|---|---|
| 1 | **Written one way.** The name is in its settled form (below), so one name is never two different texts | `form` |
| 2 | **Letters, digits, `-` and `_`.** Letters and the marks on them (accents, vowel signs) of any language, and any language's digits. No spaces, symbols or emoji, and nothing invisible or that turns the direction of the text | `form` |
| 3 | **1 to 24 letters.** A letter and the marks on it count as one, as a person counts them. At most 160 bytes in all | `form` |
| 4 | **Marks in reason.** It does not start with a mark, holds no mark twice in a row and no more than four in a row | `form` |
| 5 | **One alphabet.** All its letters belong to one, as Unicode's UTS #39 counts it: Japanese kanji with kana, Korean Hangul with hanja and Chinese with Bopomofo are each one. `-`, `_` and 0 to 9 go with any. Digits come from one number system | `mixed` |
| 6 | **Not the app's or the server's own name**, or one that looks like it: "System", "HumanityOS", and what the app calls itself and the server in each language it speaks (系统, 服务器, and 系統 in the Traditional writing) | `reserved` |
| 7 | **Nobody else's here, in any spelling of capitals** | `taken` |
| 8 | **Not one that could be taken for somebody else's here**, by its letters or by an accent (section 3) | `alike`, with that name |

Lines 1 to 6 need only the name, so the apps check them while it is typed. Lines 7 and 8 need the
server's list, so only the server can. The server checks all eight; an app's check is a kindness.

**The settled form** is Unicode's NFKC: "é" typed as one letter or as an e and an accent becomes one
letter, and the wide "Ａ" and "１" a Chinese keyboard can type become A and 1. One exception: the Thai
and Lao vowel "am" (ำ, ຳ), which NFKC takes apart, is put back together, as everybody writes it.

**What the person types is tidied first**, in the apps and again on the server: spaces round it go, a
space inside becomes `-`, invisible and direction characters are dropped (text copied from an Arabic
or Hebrew page is full of them), and the rest takes its settled form. The person sees the name they
got.

**Han with Latin** ("小明Tom") is refused. Unicode's newest edition would let it pass, because
Taiwanese is written with both; to everybody else it reads as two alphabets, which is what was ruled
out. Letting it in later is one line.

**Every script Unicode has is let in**, the rare and the ancient too. The usual list of scripts to leave
out also leaves out living ones (Hanunoo and Buhid in the Philippines, Mongolian's own letters), and
a letter's age is no danger once lookalikes are refused.

## 3. When two names are the same, or look it

- **The same name** is the same letters in any capitals, in every alphabet that has them: "Ада" and
  "АДА", "İbrahim" and "ibrahim". It finds a person: a mention, a command, a search, a profile.
- **Too close** is a different name that could be taken for it. **Lookalikes:** the Russian "Сара" (Sara) beside the
  Latin "Capa", "AIice" with a capital i beside "Alice", "B0b" with a zero beside "Bob". Each name has
  two looks, UTS #39's skeleton of the name as written and of the name in small letters. If either
  look of a new name is a look of a name somebody else holds here, the new one is refused, and the
  refusal says which name it is too close to.
- **Accents** are left out of a look, so José is refused beside Jose, Bjørn beside Bjorn and Алёна beside
  Алена: a name one accent away is as good a way to be taken for somebody. Only in Latin, Greek and
  Cyrillic. In Hindi, Thai, Arabic and Hebrew the marks are part of the word and stay in. The name
  itself keeps its accents wherever it is shown.

The two looks are kept beside each name (`registered_names`, two columns) with an index, so a sign-up
costs one lookup however many people a server has. They are only a comparison: never shown, never
sent, and worked out again for every name each time the server starts, since Unicode changes its table
every year.

People who already hold names this close keep them: only taking a new name compares looks, never
signing in under one already held, writing it in other capitals or going back to it.

**What that costs:** where someone goes by Lan, nobody else there can be Lân or Lăn, which are different
names to the people who carry them; they add something of their own (Lân-Hue). The vowel points
Arabic and Hebrew may write or leave out are not looked past, so a name with them can stand beside the
same name without. What proves who someone is stays the key and its fingerprint, never the name.

## 4. Where it holds

| Where | Now | With this |
|---|---|---|
| Sign-in and `name_change` (also `/nick`) | `well_formed` in `handlers/names.rs`, its twin in `relay.rs` | tidied, then the one check; `mixed` and `alike` are new answers |
| Somebody new's first name, before anything is kept (2027-01-01): the website's welcome step, the app's first run | learnt at the sign-in, with the account made | the same answers under the box, from `GET /api/names/<name>` (`handlers/names.rs` `api_may_take`) |
| A bot's name | its own A to Z rule in `api.rs` | the same rule, each space read as `-` |
| The name over a player in the game | a length | the character's own, spaces allowed; one nobody may go by, or that passes for somebody else's here, gives way to the name this server knows the person by |
| Finding a person by name (commands, profiles, tasks, holds after a release) | the database's compare, which knows capitals only in A to Z | the typed name is first turned into the name as registered, by its small look |
| A mention, `@name` (highlight, notification, push) | four readings; the push one stops at a `-`, so nobody named `Grok-Bot` was ever told | one reading, below |
| Names a linked server sends, in lines and in profile copies | the A to Z rule | lines 1 to 6 |
| Names the app puts in its own sentences | `honest_name` | the same function, renamed into `names` |
| The website's six copies of the A to Z pattern, and the backup file it reads | each its own | `names.js` |

**Reading a mention.** After `@`, the longest name somebody holds here that the text starts with, in
any capitals. The name must end there: the next character is not a letter or a digit, unless the
letter on either side is of a language written with no spaces (Chinese, Japanese, Thai, Lao, Khmer,
Burmese, Tibetan): "@小明你好" is a mention of 小明. A `-` or `_` at the very end may be the writer's
dash and not the name's. An `@` right after a letter is an address (ada@example.org), again unless
that letter's language writes no spaces. A bot's spaces are written as dashes (`@Deploy-Bot`). A line
is read for its first 50. `@everyone` and `@here` stay as they are.

**An older server** refuses a new kind of name at sign-in, and today's apps already carry on there
without one, saying so. An older linked server skips a line or a profile copy under such a name and
goes on with the next; its log says why. Nothing stalls, and the name works there once it updates.

**Right-to-left names** are kept from turning the text round them: the website isolates each name
(CSS `unicode-bidi: isolate`), and the desktop already lays such text out properly
([typography.md](typography.md)). A message's lines each run the way their own first letter does, so an
Arabic line with an `@name` in it reads from the right (`unicode-bidi: plaintext`, held by
`scripts/tests/chat-direction-web.test.js`).

## 5. What it adds

One crate, `unicode-security` 0.1.3 (104 KB), in the app and the server: the one-alphabet test and the
lookalike table. The website uses what JavaScript already knows, and a short generated list of the
letters that can imitate a reserved name. No setting: a rule an owner could loosen would let one
server list names the others refuse.

## 6. Steps, each checked before the next

1. The rule in Rust with the table of cases, each case seen to fail once with its rule taken out.
2. The website's twin on the same table.
3. The server: the check at sign-in and at a change, the two looks, finding people, bots, the game.
4. Mentions, one reading in both apps and the server.
5. The words, in English and Chinese, and both apps' name boxes.
6. A local server with people named 小明, Ада, محمد, ひろし and 민준: sign up, rename, mention, message,
   search, and a lookalike refused, on the desktop and at phone width.

## 7. Limits

- **Apostrophes and dots inside a name** ("Дар'я", "O'Brien", Catalan "l·l") are refused, as today.
- **The invisible joiner** Persian and some Indian spellings use is dropped: Ali and Reza written as
  one name with a joiner between them become "علیرضا". Write a `-` to keep the two parts apart.
- **Channel names** stay a to z: they are typed in links and commands. A question of its own.
- **Two linked servers** may each have someone with the same name, or with lookalikes. A line from
  another server says which server it came from.
