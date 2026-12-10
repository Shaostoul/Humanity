# Organisation promises: seven questions (brief, 2026-12-08)

Both reviewers find the design ready. Example group: Ana the founder, Ben and Cara her co-founders, Dev and Fay
members.

## Q1. Starting a group with a minute book

Ana must name at least one co-founder (Ben and Cara). Nothing is final, and Ana cannot hand the group over, until
more than half of the co-founders accept (here, both). Even afterwards, Ana with one of them can split the group
over a new first page, and with both can switch to it outright; that undoes every joining, role and handover
since, and results since show as "provisional" or "disputed", never as a different result. A co-founder who is
secretly Ana's second account counts toward that half. If Ana's phone and laptop write the same page at once,
results wait until enough members tap "Keep this page".

**Changed:** the founder's remaining hold, and handovers waiting for the co-founders, are new. A founder with a
hidden second account could still switch the first page after the others accepted.

**Recommendation:** accept, with handovers once more than half accept.

- **Handovers after half accept** (recommended): handovers work once more than half of the co-founders accept.
- **Handovers after all accept:** safer against a fake co-founder, but one who never accepts blocks handovers for
  good.

## Q2. Votes from someone who was removed

Ana removes Dev. With a book, Dev's vote counts only if the clerk recorded it before the page recording his
removal. Without a book, Dev can still vote from his out-of-date copy until the question closes, and it can be
counted if a phone that has not heard of the removal passes it on. Your phone refuses his changes once it hears;
a laptop of yours that has not heard takes them until your phone sees one and checks again (at its next
connection, or within a day if it stays connected). If whoever removed Dev later makes the removal vanish from
everyone's copy, Dev is a member again, but the server keeps refusing his changes to you for up to about six
months.

**Changed:** these exceptions are new. A laptop that had not heard of a removal could let the removed person's
changes back in for months; now only until your next check.

**Recommendation:** accept.

- **Accept** (recommended): these limits are how removal works.
- **Rely on book default:** take Q7's book default, so most groups get the stricter rule.

## Q3. When a vote result is final

With a book, the card counts "recorded: 12 of 30", and the result becomes final on your phone once more than half
of the members' apps have caught up with that page, which happens when they open the group. Quiet groups
therefore wait. Once final, it can turn "disputed" only with the clerk and someone behind both versions of a page,
and it never becomes a different result. Without a book nothing records when a vote was cast, so Fay and an
organiser can sign a newer vote from an old copy, dated before the deadline, and change a counted result months
later; the app cannot tell which votes came late.

**Changed:** "final" now needs a majority, and late votes are no longer listed. A clerk alone could show one
result as final to some members and a different one to others, and an old copy can always back-date a vote.

**Recommendation:** accept, or choose a book by default (Q7).

- **Majority makes it final** (recommended): final once more than half of the members have caught up.
- **One other member suffices:** final sooner in quiet groups, but a clerk's second account counts as that one.

## Q4. How big and how long-lived a group can be

A group works best with up to 64 members and has about 10,000 changes in its whole life. With a book, 64 members
each making a change a day last about two and a half months; 20 members, about six months; a quiet group of 64,
about ten months; without a book, about a fifth longer. When the life runs out nobody can make new changes, and
the history stays readable.

**Changed:** nothing broke here; measuring showed that a book's pages and automatic "caught up" entries take about
a sixth of a group's life.

**Recommendation:** accept, and build "volumes", which renew a group's life, right after the first build.

- **Accept, volumes next** (recommended): ship with these limits; volumes come next.
- **Volumes in first build:** groups never run out, but the first build arrives later.

## Q5. What a group without a book cannot promise

Ana hands the group to Ben; months later Cara, an organiser at the time, signs Ben's removal from an old copy and
the handover is undone. If Ana also hands it, from an old copy, to her own second account, nobody owns the group
until one of the two declines, or later removals end it, which can hand it back to Ana; meanwhile nobody can
appoint or remove organisers. Invitations never expire, and one member can use up the group's whole life or fill
every phone with up to about 8 GB. A book prevents most of this, though one member can still use up the life in
about 75 days.

**Changed:** your "Accept for now" covered a double handover that never goes back to the giver. Removals signed
later from an old copy can hand it back, and nothing can tell them from honest ones.

**Recommendation:** accept; groups that need these protections keep a book (Q7).

- **Accept; book protects** (recommended): these are the no-book limits, said plainly.
- **Members vote on owner:** a later step where members settle clashing handovers by vote.

## Q6. Letting group members send updates to your app

When Fay joins, a ticked box lets the group's members send her app the group's changes, never ordinary messages,
and the permission renews itself while they are members. If Ana removes Dev, Fay's devices withdraw it and the
server stops carrying his changes, with the exceptions in Q2. Fay can turn it off for the whole group, one member
or a former member. The server can work out who is in a group, never which group or anything inside it.

**Changed:** you approved this on 2026-11-15. The laptop problem in Q2 added the exceptions, and a check of what
is withdrawn whenever your devices connect and daily.

**Recommendation:** accept, and build it first.

- **Accept, build first** (recommended): build it before the rest of the group work.
- **Untick the box by default:** more private, but your copy stops updating until you tick it.

## Q7. Should new groups start with a minute book?

With the book on by default, Ana's founding form asks for co-founders and states both costs: nothing is final
until they accept, and results wait for the clerk and for more than half of the members. Someone starting alone
turns the book off and first sees what a group without one cannot promise (Q3, Q5).

**Changed:** you chose "Keep both, default no book" before the no-book limits in Q3 and Q5 were known. Without a
book, anyone with an old copy can quietly undo an organiser's acts or change a counted result.

**Recommendation (not a decision):** a book by default, following your 2026-10-09 rule of safe by default.

- **Book by default** (recommended): the silent harms then need a deliberate choice.
- **Keep no-book default:** your 2026-12-07 answer; suits casual groups with nothing worth taking.

## What you accepted on 2026-12-07, and what it is now

| # | Promise | Accepted 2026-12-07 | Now |
|---|---|---|---|
| 1 | No book: removing an organiser | It undoes what they did at that moment, their invitees' votes included. | It undoes what the remover had not seen, closes included, even signed later from an old copy. |
| 2 | No book: counted votes | A counted vote is never removed; only the voter can replace it. | A voter and an organiser together can change a counted result long afterwards. |
| 3 | No book: late votes | The app lists late votes on the result. | The app cannot tell which votes came late. |
| 4 | No book: same result everywhere | Phones with the same messages show the same result. | That holds once each phone has caught up with the close, within one volume; across a new volume, once every member's phone follows the same one (v16). |
| 5 | No book: two handovers | Nobody owns the group until a taker declines, never back to the giver. | The same, except later removals can end it and hand it back. |
| 6 | Book: two versions of a page | The version more members built on wins; a tie waits for "Keep this page". | The version more members chose last wins; undecided members are asked to choose. |
| 7 | Book: what takes "final" away | Only a clerk, former clerk or owner signing two versions. | Final needs a majority; the clerk with someone behind both versions, or the founder with co-founders, can take it away. |

## What is not changing

- Both kinds of group stay, chosen once at creation ("Both, group's choice"), shown side by side on the founding form.
- With a book, a result on your phone is final, disputed or provisional, never a different one; page versions are settled by "Members' signed activity".
- Without a book, nobody needs to be online, and phones holding the same messages still agree on the result (v16:
  within one volume, as row 4 of the table above now says).

## His answers (2026-12-09)

All seven recommendations accepted ("I'm happy with your suggestions"), except Q4, where he asked, verbatim: "Why
bother putting arbitrary limits if these groups are meant to survive forever?"

- **Q1:** handovers once more than half of the co-founders accept.
- **Q2, Q3, Q5, Q6:** accepted as written (Q3: final once more than half of the members have caught up; Q6:
  build the update permission first, ticked by default).
- **Q4: volumes in the first build.** The limit is not chosen for its own sake: one signed history has to be
  sent whole to every newcomer (about 121 to 141 MiB and 25 minutes at 10,000 changes) and checked and kept on
  every phone (75 to 80 MB), so a single history cannot grow forever. Volumes close a full history with a
  signed summary and start the next one, so a newcomer fetches only the current volume and a group never runs
  out. His answer means a group must never run out in the first build: renewal (section 11's rung 7) moves
  ahead of shipping.
- **Q7: a minute book by default for new groups.** This replaces his 2026-12-07 "Keep both, default no book";
  both kinds stay, and someone starting alone turns the book off after seeing what a group without one cannot
  promise.

**Q8 and Q9, answered the same day (2026-12-09, after v15):**

- **Q9: option A.** He chose the recommendation, verbatim: "Let's go with this." In a group without a minute
  book only the owner or an organiser may start the next volume; if all of them leave for good, the group stops
  after about 9,500 changes and its history stays readable.
- **Q8: accepted as written** (the plain-words text members are told when a new volume starts, design v15
  section 10), verbatim: "Okay. Sounds good."

**What the reviews of v15 found after you answered (design v16, 2026-12-09).** None of this is a new choice: each
line is what your answers already cost, now said plainly, and nothing you chose changes. A minute book, already the
default for new groups, avoids all of the Q9 lines.

- **Beside Q9 (option A), three things the words did not say:**
  - "Nobody else can quietly reset the group" is not quite true. An organiser who was just removed, or an owner who
    just handed the group over, can still start a new volume on the phones that have not yet heard of the removal
    or the handover, and those phones stay in that volume even after they hear, until their person chooses.
  - **The group can split in two.** If an organiser is removed at about the moment their app starts a new volume,
    the phones that heard of the new volume first stay in it, and the others carry on in another leader's new
    volume. Both halves then hold the same messages but sit in different volumes, for good, until people choose.
    An organiser who is allowed to remove another can cause this on purpose. The app shows everyone on the removed
    organiser's side who started each volume and that the starter was removed, and asks them to choose; it never
    moves anyone by itself, because that would let whoever signs a removal move everyone. So "phones with the same
    messages show the same result" now holds within one volume (the table below, row 4).
  - **A disputed ownership no longer stops the group.** If an owner hands the group to two people at once and
    nobody owns it, the former owner's app keeps starting new volumes until the dispute ends; without that, a group
    with no organisers would have stopped for good.
- **Beside Q8:** "No clerk can prevent that" is now true in every case (before, a clerk who filled the last page to
  the very brim could still stop it; the owner's appointment of a new clerk now always goes through). Two sentences
  are added to what members are told: if one member filled the volume with changes that a vote had already
  counted, the new volume may also leave out other members' newest changes, and their apps offer to sign them again;
  and a phone or browser that lost its copy gets it at once from another device of the same person, or, with no
  other device and no friend in the group, cannot send to the group until a member's app renews its permission
  (within about three months) or a member presses "Send my pass again".
- **Beside Q4:** in the first build a group can have up to 3,400 members. Past that, the summary every newcomer
  downloads at each new volume would be too big for phones to take in one piece; the app says so and invites no
  one more. This is not a limit on how long a group lives; it is lifted when village scale is built.

**Option A confirmed with these lines in view (2026-12-09).** Told the three Q9 lines above and the member cap in
plain words, he kept the choice, verbatim: "Let's just go with option A." Option B is not to be raised again for
these reasons.

**What the reviews of v16 found (design v17, 2026-12-10).** Your answers stand. Two things below change what you
were told; the rest of the reviews' findings are fixed in the rules and need no words from you. One new question
follows (Q10).

- **Beside Q9 (option A): what a full volume leaves out, now in a fixed order.** When a new volume would be too big
  to start, the app starting it leaves out some of the newest changes, to be offered for signing again. Before, a
  member could choose what got left out by how they spread a flood of changes, and could make it drop the very
  change that removed someone, bringing that person back. Now it leaves out whole people's newest changes in a fixed
  order: people who are no longer members first, then ordinary members (and people who left), and the owner and
  organisers last. So a removal can no longer be dropped that way while any member's newest changes are left to
  leave out. What a member can still do, using several spare accounts that are members: make the new volume leave
  out other members' newest changes, which their apps then offer to sign again. "Nobody else can quietly reset the
  group" is a little weaker than it sounds for that reason, though nothing anyone signed is lost for good.
- **Beside Q9's third line (the disputed ownership):** it turned out a former owner can cause the dispute on purpose,
  with a second account of their own, and keep the power to start volumes. That is now a question for you, Q10.
- **Fixed in the rules, no words needed:** an organiser can no longer stop every other leader from ever starting a
  volume (a leader's app now goes on once nobody can send it what it is waiting for, and says so); every phone left
  in a split is asked, whatever caused the split; and the owner can always appoint a new clerk.
- **Beside Q8:** the figures grew, because real group changes are bigger than the estimate: "Check the whole history"
  is about 145 MB a volume (it said about 100 MB), and a new member joining from the newest volume downloads about
  145 MB over about 24 minutes (it said about 20 minutes and 100 to 116 MB). Nothing else in Q8 changes.
- **Beside Q4:** the 3,400-member limit is now kept by every phone, not only by each leader's app, so two leaders
  inviting people at the same moment cannot push a group past it. If that happens, the newest people to accept are
  told the group was full.

## Q10. Who may start a new volume while ownership is disputed? (new, 2026-12-10)

**What it is about.** In a group without a minute book, if the owner's app hands the group to two people at once
(for example from a phone and from an old copy on a laptop), nobody owns it until one of the two says no ("Decline").
Something has to keep starting new volumes meanwhile, or a group with no organisers stops when its volume is full.
Until now the person who handed it over kept doing that. The review found that this person can set the dispute up on
purpose: hand the group to someone, then, from an old copy, hand it to a second account of their own that will never
decline. Nothing in the group's history can tell that second account from a real new owner. (A second problem, that
this person kept the power even after being removed from the group, is simply fixed.)

> While a group without a minute book has been handed to two people at once, and neither has declined yet, who may
> start its next volume when one fills?
>
> **(1)** The person who handed it over, while still a member. The group never stops. But someone who plays the
> trick keeps the power to start volumes for as long as their second account refuses to decline, and the real new
> owner's only way out, declining, gives the group to that second account.
>
> **(2)** Each of the two people it was handed to, while members. The group never stops, and the real new owner can
> start volumes from the moment they accept. Someone who plays the trick still has that power through their second
> account, and the dispute lasts until one of the two declines; but the real new owner is no longer locked out.
>
> **(3)** Nobody, until one of them declines. Nobody gains from the trick, but a group with no organisers stops when
> its volume is full; if the second account never declines, the real new owner must decline (giving the group to
> it) or leave the group stopped.
>
> **Recommendation: 2.** It is the only choice that never stops the group and never locks the real new owner out.
> Under every choice an organiser can end the dispute by removing the account that should not have the group, and
> with a minute book (the default) none of this arises.
>
> Answer "1", "2" or "3".

Until you answer, the rules are written with option 2 (design v17, section 10, Q10).

**Simplified (2026-12-10).** Asked "I almost feel like we're overcomplicating this", he was offered dropping groups
with no minute keeper and volumes from the first build, reversing the 2026-12-09 choice of both modes and volumes in
the first build, and answered, verbatim: "Yeah, let's do that." Q10 is withdrawn; option A and the volume rules stay
in design v17 as the record. Next: calendar, announcements and group chat in the existing pages ("I want to avoid as
many duplicate pages as possible."), then votes with the minute book.
