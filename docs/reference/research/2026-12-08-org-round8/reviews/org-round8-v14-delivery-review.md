# Round eight, v14: the delivery critic's review (2026-12-09)

Reviewed: `design.md` v14 (commit 63231c36c). The critic's scratch scripts were kept in the
session's scratchpad (`orgdel14-d5-traces.mjs`, `-d5-traces2`, `-d5-refresh`, `-door-refresh`,
`-summary-size`, `-verify-time`), each with its output; the D5 traces import the kept v13 models
from `scripts/`.

**Verdict: KEEP v14 with specification lines. Rung 0 passes D5 and can be built, with one D10 test
line added. The volumes rung is NOT READY until the lines below are written.** Nothing needs
redesigning, but four delivery gaps would break volumes as written. None touches a device holding
the whole history; all four hit devices that start from a turn, which on the website is the normal
case after the browser evicts its storage.

## Item 1: D5 for rung 0. PASS

- **The diff.** Section 2 of v13 and v14 is identical. D5 is v13's word for word plus the *Across
  volumes* bullet. The only other change is a parenthetical in D4's *What a join needs*: "nothing in
  the door changes"; finding 2 shows that is false for the volumes rung.
- **Read right after a switch is turned back on** (trace A): the removal is undone while the switch
  is off, a laptop holding both entries turns it on and closes, the phone is away. v13 refuses the
  current member on no days; v13lazy refuses them 41 days (days 100 to 140), so the trace can go red.
- **The pushed-out bound with `under_until`** (the rules critic's v13 model with `pushOut`): B1,
  the switch cycled four times with the last pair straddling day 287: v13 refuses to day 285, v12 to
  day 487. B3, the switch turned on on day 287: v13 refuses to day 287, v12 to day 472. "Up to 187
  days" holds.
- **A second loss while the switch is off** (trace C): when the returned row lapses at 287 the door
  is open 1 day, then the dropped-note write closes it.
- **D10 line to add.** Neither kept model runs One record's refresh ("withdraws it again when under
  90 days remain"), so "the tag is kept beneath a switch" was never tested across a refresh. An
  implementation that rewrites the row on the repeat (`cert_revoke {org: switch}` carries no tag)
  loses the row kept beneath it: open 132 days, against 1 day when kept (`orgdel14-d5-refresh`),
  v11's N1-twice hole back. Add to D10: *"A switch over a removal row, withdrawn again at under 90
  days, keeps its `tag` and `under_until`; turned back on, it brings the removal row back."* Add to
  D5 *Kinds*: *"A repeated `switch` withdrawal moves only `org_until`."*
- **Citation drift** (meaning holds): msg_handlers.rs:468-474 is now 478-483; mute 509-520; the rate
  check 547-551; relay/mod.rs:1850-1851 is now 1853-1854; D2's `dm_gate` reach.rs:414 is now 446;
  noble-pq.bundle.js:1075 is now 1076. Storage citations hold.

## Findings, ranked

### 1. BLOCKER (volumes): only a fresh newcomer has a way to receive the summary Σ (REFUTED)

V6 names three kinds of device that start from a turn: a newcomer, a restored install, and the
website after its storage was cleared. Only the first has a sender (X3's joining stream, from the
inviter, after the acceptance). X2 answers only entries; Σ is not an entry and no rule answers a
want for it. X2's answer is "the past of the wanted ids" with no cut at the root, and 5.1 defines
"past" as transitive across turns (only X3's stream is cut), so a device holding nothing gets the
whole history from the founding and still no Σ. D3's gate makes it worse: a device with an empty
store drops every door note, so it cannot even receive an answer.

Failure: a newcomer accepts on day 0 and closes the app; the stream is door mail, expiring after 7
days (D7); the newcomer opens on day 8 and nothing ever sends T and Σ again. The same happens to a
website Safari cleared after its 7 days. Section 6's "a browser that deletes the copy costs a fresh
start from the newest turn" has no rule behind it.

Lines to add:
- **X2:** *"A want may name a turn: a member answers with the turn and Σ (in parts, finding 4) to a
  device of a current member or of an applying acceptance. An answer to a device that holds a turn
  is cut at the newest turn it holds."*
- **X1:** *"A device holding no copy asks the first member it hears from for the root named in that
  member's told seeds."*
- **D3:** *"A device of a member holding no copy of organisation X unseals a door note and takes,
  only from a sender whose note came through this key's own pass for X (serial recomputed from the
  seed and X's id), the newest turn, Σ and answers to its wants, trusting them as V8's newcomer
  does."*

### 2. BLOCKER (volumes): Σ lists members by fingerprint only, but key cards are fetched only by full key (REFUTED)

`key_card_request {keys}` and `GET /api/key-card/{key}` (src/relay/handlers/key_cards.rs:157-184);
`cards_for` refuses any text that is not a key; a fingerprint is a truncated BLAKE3 of the key
(did.rs:35-42) and cannot be inverted. So V5's "reached through their key card, checked against the
fingerprint" cannot happen. A device starting from a turn has no key for a member silent since it,
so it cannot mint its pass for them (D4), seal notes to them (T11), or compute their serial (D5
*Reconciling*, *Renewal*). In v13 every member's joining entry, carrying their key, was in the
stream.

Line to add: *"Σ `members` carries each member's key (1,952 bytes), checked against the
fingerprint."* Sizes: 145 KiB (4 notes as base64) at 64 members; 5.1 MiB (131 notes, about 2.3 more
minutes of join) at 2,500. The alternative, a relay lookup by fingerprint, is a relay change.

### 3. HIGH (volumes, the door): Σ `losses` lists only keys lost *at* the turn (REFUTED as described in D5 and V-e)

A removal undone before the turn is never listed, so a device starting from the turn cannot match
that row's tag. Trace D: removal day 100 (row until 287), undo day 110, turn about day 115; the
person's website last open day 101 restarts from the turn day 140. From the turn: the current member
is refused 178 days (110 to 287). With the whole history: 30 days. The widening is the row's
remaining life, up to 187 days. D5's parenthetical and V-e name "older than the newest 4,096"
instead, which is nearly empty at honest churn (4,096 losses take at least 186 days at under 22 a
day).

Line to change in V5: *"`losses`: the newest `LOSSES_MAX` keys lost at any point in the summarised
volume or listed in the previous Σ, each with its keeping entries, whether still in force or since
undone."* With that, *Across volumes*' "counts a listed entry as held" works unchanged. Add one
sentence to Q6 or Q8 about a restarted phone refusing a re-admitted member for up to about six
months.

### 4. MEDIUM: Σ must be split and has no size ceiling

Entries travel as base64 (`payload_b64`, scripts/tests/fixtures/org-log-v1.json). So carried, Σ at
250 members takes 2 notes, not 1 (60,724 characters against D6's 53,000); at 2,500, 8 notes, not 6.
At v14's own caps: 4,096 losses at 64 members is 278 KiB (8 notes); with 16 keeping entries each,
2.3 MB (60 notes). Standing questions never close (round seven's `Refusal::Standing`) and carry from
turn to turn uncapped: 1,000 make 638 KiB. Without a book, the closes and their counts reach 5.3 MB
at 2,500 members.

Lines to add: *"Σ travels as base64 in parts of at most 53,000 characters, each naming the turn id,
its index and the count. Parts are kept outside the park until complete, the hash is checked over
the joined bytes, and missing parts are asked for by index. Each part counts as 7 entries against
`ANSWER_MAX` and `ANSWER_PER_PERSON_MAX`."* Plus a `SUMMARY_MAX`, or a cap on standing questions
carried in Σ.

### 5. MEDIUM: deterministic signing (V4) CONFIRMED, but the cited test line is wrong and one field is not fixed

pq.js:100 is hedged today; bundle:1076 uses zero randomness when `extraEntropy === false`.
pq-cross.test.js:104 is noble reproducing its own output, not a cross-implementation check. The real
proof: pq-cross.test.js:82 (noble's deterministic signature equals the Rust fixture),
pq_cross_tests.rs:189 (Rust equals noble's), and the NIST ACVP ML-DSA-65 external deterministic
group (tgId 3, 15 vectors with contexts) run by both pq-acvp.test.js and pq_acvp_tests.rs. pq-cross
6 of 6 and pq-acvp 5 of 5 pass. Fix the citations in V4, assumption 16 and the summary script's
header.

The gap: V4's "every field fixed by V1 or V3" leaves out `dev` (S3', P1 rule 11); a turn carrying
its writer's `dev` makes two objects from one keeper's two devices. Line: *"A turn carries no
`dev`."*

### 6. MEDIUM-LOW: the join figures

99 to 116 MiB and 19 s of signature checks hold (JS verify 2.15 ms here). "At most 20.5 minutes" is
not an upper bound: it is 1,173 notes at 1.05 s from an idle inviter with the crossing page only 6
entries over the fill. v13's busy-inviter figure (95 minutes) scales to about 78; after a keeper
outage the crossing page can hold up to 9,488 entries: about 1,357 notes, 23.7 minutes, 115 to 134
MiB; with members' unrecorded entries (up to 128 each), 2,527 notes and 214 to 249 MiB, more than
D2's 192 MiB daily streaming allowance, so two days from one inviter. The inviter-offline row was
not updated: about 26 minutes with six answerers, 2.6 hours with one. Q8's whole-history alternative
("about four hours and 1.4 GB") leaves out D2's budget: 6 to 7 days from one inviter. "Check the
whole history" has the same cost, unstated.

### 7. LOW: storage

For groups of 64 or fewer, keeping every old volume is acceptable through the pilot's first year
*if the website stores bytes*. The store section 6 says to copy (chat-dm-store.js:186) saves
ciphertext as `Array.from(ct)`: 23,520 bytes against 8,549 per entry (v8.serialize), so 193 MB a
volume and 1.0 to 1.2 GB a year in case (a). Line: *"Parts store ciphertext as bytes (Uint8Array),
never arrays of numbers."* Assumption 15 should test a year of case (a), about 400 MB, not one
10,000-entry copy. Village scale is outside the first build (delivery supports 64). What must move
earlier is the restart path (findings 1 to 3), not forgetting old volumes; and request
`navigator.storage.persist()` in rung 0 itself. Optionally the website could forget volumes older
than the previous turn, since V12 makes a rival's sender supply its past (the rules critic's to
check against L5).

## Item 3 (V13)

"No relay record changes at a turn" is true. "A device that started from a turn matches every tag
it must" is false: losses undone before the turn are never listed (3), and members silent since the
turn have no key (2). The widening is up to 187 days per row.

## Item 2

"A turn reaches existing members as one entry each, never a summary" holds. The newcomer's figures
hold only as typical cases (6); the summary sizes need base64 and splitting (4); the join's door
step has no keys for members silent since the turn (2).

## Lessons

A checkpoint that replaces history must carry everything a device needs to *reach* the people in
it, not only to *judge* them: keys as well as fingerprints, undone losses as well as standing ones.
It also needs a sender for every kind of device that starts from it. Separately, a model that never
runs a periodic refresh cannot show a property survives it.
