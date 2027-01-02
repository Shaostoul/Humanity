# Votes one can choose in, and a vote that leads to another

**Status:** planned 2027-01-01; rungs 1 to 3 being built on branch `claude/votes-choices`.
Code: `crates/humanity-protocol/src/open_votes.rs` (what a question is, and who leads),
`src/relay/storage/open_votes.rs` (keeps and counts), `src/relay/api_v2_governance.rs` (serves),
`src/gui/pages/votes_open.rs` and `web/pages/votes-open.js` (shows). Data:
`data/governance/proposal_types.ron` (the rule), `data/governance/first_votes.json` (votes ready to be opened),
`data/governance/pictures/`. Beside it: [scheduled-revotes.md](scheduled-revotes.md).

## What was asked (operator, 2027-01-01)

> "should we keep the default appearance on the main mothership or change the various aspects? ... We could have a
> chain vote. Vote to stay doesn't chain. Vote to chain allows the preview of the available options. We could start
> with 10 versions you create that people vote on. Keep the vote indefinite. Then we can have another voting thing
> where people vote on other player's creations"

> "Why don't you create some of the votes? I trust you to word it properly."

Until now a proposal was yes, no or abstain, always had a last day, and a vote was final.

## An open question

A new kind of proposal beside the nine there are: `open_question`. It differs in four ways, and always in all four, so
there is one thing to understand and not sixteen mixtures.

| | The other nine kinds | An open question |
|---|---|---|
| Answers | yes, no, abstain | 2 to 12 of its own, each with words and, if it has one, a picture |
| Ends | on a day | never |
| A vote | is final | can be given anew: the newer one counts, the older one is kept |
| Counts | by trust | every person once, the same |

The question, its answers and their pictures' names are in what the person who opens it signs. Nobody can change a word
of it later, the server included.

## When there is no last day, what has been decided?

**The answer is whichever leads, and everybody sees it live. It becomes the decision once it has led for 30 days, with at
least 10 people having voted.** It stays the decision until another answer has done the same.

- To take the lead an answer needs **more** votes than the one that leads. Drawing level changes nothing, so one person
  going back and forth can't keep starting the 30 days again.
- 30 and 10 are `lead_days` and `min_voters` under `open_question` in `data/governance/proposal_types.ron`: a server's owner
  changes them with a text editor. The page says both numbers, always.
- The server writes down who leads and since when as the votes arrive, by its own clock. A date in a vote is the
  voter's own claim, so it can't be used for how long something has led.
- A decision is what people want, not a switch: somebody still has to build it. Nothing in the game changes by itself.

Not chosen: a last day (the operator wants none); "whatever leads today" alone (five friends would change the ship in an
evening); a share such as two thirds (with ten answers none may ever reach it).

## One person, one vote

- One vote counts for each person on each question. The database itself allows no second row.
- **A newer vote takes the older one's place; both signed votes are kept.** "Newer" is the time the person signed it, so a
  copy of an old vote sent again by somebody else changes nothing. A time more than ten minutes ahead is refused, or a
  person could lock themselves out with a wrong clock.
- **Everybody counts the same.** In the other nine kinds a vote weighs as much as others trust the voter, and a newcomer
  weighs nothing. For "which look do you like?" that would be wrong: it would leave out exactly the people we ask.
- **Members only.** Anybody can make a key, so anybody could make a hundred. Who votes here must have joined this server.
  That slows a cheat down and doesn't stop one; the 30 days and the open list of votes are the rest of the defense. If it
  ever happens, the next step is to count only people somebody has vouched for.
- AI agents don't vote, as everywhere (the Accord).
- Erasing one's account takes all one's votes on open questions away, the older ones too, and the lead is worked out anew within the hour.

**Found while planning:** a vote that arrived after a proposal's last day was counted all the same, and its sender was
told "recorded". The door now says no, in words, to a vote that is too late, too early, for an answer that is not there,
or from somebody who has not joined.

## A vote that leads to another

The second question is signed together with the first, by the same person, and says what it waits for: `opens_after` (the
first question) and `opens_on` (the answer that opens it). The server keeps it shut until that answer is the **decision**
of the first, then opens it. So the server never writes a question, and no second signature is needed on the day.

- While it waits, everybody can see it, with all its pictures: "Opens when 'Paint it' has been decided". That is the
  preview the operator asked for.
- A second question only hangs on a first one of the same author. Otherwise anybody could hang theirs on ours.
- If people change their minds and "Keep it plain" becomes the decision again, the second stays open and says that it counts
  while "Paint it" is the decision.
- A chain can go on: a second question can have a third. A question never waits for itself: the first has to exist first.

## Who opens them

**Whoever runs the server: its owner and its admins.** A question without a last day never leaves the page by itself, so
it isn't for everybody until there is a way to take one down (rung 4). The server turns others away, in words.

**The operator, with their own key. Claude writes the words and has no key, no account and no signature** (decided before:
no AI identity). The question says "Written by Claude", a line in what is signed, and under it who opened it.

`data/governance/first_votes.json` holds votes that are ready: the question, two sentences on why it matters, the answers,
a credit and, for a vote that leads on, the second one. On the Votes page whoever runs the server sees them as cards,
"Ready to open", each with one button: **Open this vote**. The press signs the question (and the one that waits for it)
and sends it. An opened one leaves the list, because its `ready_made` name is in what was signed. Anybody else doesn't see
the list: ten people would open the same vote ten times.

## What a person sees

```
 Should the mothership keep its plain look?                          no last day
 The ship shows its real materials today: golden film, steel, carbon ...
 +--------------------------+  +--------------------------+
 | [picture]                |  | [picture]                |
 | Keep it plain            |  | Paint it                 |
 | ██████████░░  14 people  |  | █████░░░░░░░   6 people  |
 | Leads, for 9 days        |  | Opens: Which look?       |
 | [ Your vote ]            |  | [ Choose this ]          |
 +--------------------------+  +--------------------------+
 20 people voted. An answer is decided once it has led for 30 days with at least 10 people.
 You can change your vote at any time. Your older vote is kept.
 Written by Claude. Opened by <name>.
```

Ten looks are the same cards, one to a row on a phone and two on a computer (three where that leaves none alone); "Look
closer" shows a picture as wide as the page.

The pictures of the ten looks are parts of the drawings made for them on 2027-01-01 (`docs/design/ship-generator.md` is how
the ship itself is made); the plain one is the ship as the game's own code draws it. Each is 1200 x 600 and under 150 KB.

## What is stored and served

- Signed, in `proposal_v1`: `proposal_type: "open_question"`, `scope`, `title`, `body`, `opens_at`, `choices` (a list of
  `{ id, label, about?, picture? }`), and where they apply `written_by`, `ready_made`, `opens_after`, `opens_on`. No
  `closes_at`. `picture` is the name of a file in `data/governance/pictures/`, never an address. A vote stays
  `vote_v1 { choice }`, with the id of an answer as its `choice`.
- One new table, `open_questions`: the ids of the answers, who leads and since when, what was decided and when, what it
  waits for. `proposals` keeps its columns; a question without an end has the last day a browser can hold as `closes_at`.
- `GET /api/v2/proposals/{id}/tally` answers for an open question with the people for each answer, the leader and since
  when, the decision and since when, and the two numbers of the rule.
- Linked servers: an open question belongs to the server it was asked on (`scope` "local"). One for every server needs an
  answer to "whose clock counts the 30 days?" first, and is not part of this.

## The rungs

1. **The server counts.** The kind, the table, the lead, the decision, a newer vote, the second question, the door that
   says no, erasing. Tests: one person one vote; ten people and thirty days to the minute; drawing level; an old vote sent
   again; the second question stays shut until the day, then opens.
2. **Both pages show it.** Cards with pictures, choosing, changing one's mind, how long the lead has lasted, the preview of
   the second question.
3. **Ready-made votes.** The list, the button, and the five first votes with the ten looks as a second question.
4. **Questions by everybody.** "New proposal" offers "A question with answers of your own": 2 to 12 lines of words, and
   those who run the server can take one down, saying why.
5. **People's own looks.** A look is a list of up to 12 layers in a text file, 1 to 5 KB (`docs/design/ship-looks.md` (planned), on its way).
   Somebody sends theirs, signed; the app draws its picture; it joins a question whose answers may grow. Needs: looks that
   the game can draw, room for more than 12 answers (a search, the newest, the most liked), and a way to take down what
   breaks the rules. Planned once the ten looks are in the game.

## Still open

- Should an open question count everybody the same, as built, or only people somebody has vouched for? Worth asking again
  when strangers arrive.
- Notices: "the vote you took part in has been decided" and "the second vote is open" are not built.
