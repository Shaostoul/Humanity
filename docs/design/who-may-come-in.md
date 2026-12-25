# Who may come into your home

A plan (2026-12-25). Rung 1 is written, and has not been walked by two players yet; the rest is not built. It is for one choice every person makes about their home on a server: who may walk
in, which rooms they see, and how somebody at the door asks. The operator wants their own home on the ship "fully unlocked and
explorable" for everybody, so **home number 1 is the first open house**. The list of who decides what gives this choice to the person who
lives there, never to the server's owner and never to a vote.

It builds on the household permits, which exist: [ship-homes-increment-5b-plan.md](ship-homes-increment-5b-plan.md), sections
3.1 to 3.8. Code and data today: `src/engine/household.rs`, `src/engine/household_world.rs`, `src/net/household.rs`,
`src/relay/handlers/shared_build.rs`, `src/relay/handlers/home_doors.rs` (the server's own line at the gate),
`crates/humanity-protocol/src/pq_crypto.rs` (`build_plot_permit`), `data/ship/household.ron`.

## 1. What there is today

- **Nobody walks in unless you gave them a permit.** Everyone else is stopped at the edge of the street, and
  the home beyond it is only drawn for them (`ship_segments` in `crates/humanity-ship/src/wall_collision.rs`).
- **A household permit is one thing with two powers**: whoever holds it may come in and may build. You cannot let a friend
  look round without also letting them build.
- **You give each one by hand**, to one friend, for 90 days at most.
- **A visitor does not see your home.** They stand in the standard house of its kind: no furniture, no machines, nothing you
  changed but the pieces built on a server.
- **There is no way to knock**, and no way to ask a guest to go but to take their permit back.

## 2. The choice

One line on the Home page, in the Household card: **Who may come in**.

| Choice | What it means | Words under it |
|---|---|---|
| **Nobody** (as every home starts) | only your household: those you gave a permit by name | "Everyone else can knock." |
| **Friends** | and the people you follow who follow you back here | "They can look round, sit down and use the lift and the lamps. They cannot build, move or take anything." |
| **Everybody** | and anyone on this server | "The same for everyone here. A small sign by your door and on the map says your home is open, and whoever comes in can tell whose home it is." |

**Everybody is asked once more before it is on**, in one sentence with two buttons: "People will know this is your home. Open it?"
It is the one choice of the three that tells strangers where somebody lives, so it is never the one a hand lands on by accident.

And under it, for all three:

- **Rooms that stay shut.** A tick for each room, the bedroom and the bathroom ticked to begin with. A shut room's door stays
  shut for guests, and what is in it never leaves your computer (section 5).
- **Garden.** "People may walk in the garden": with it off, the gate is where a guest stops.

Every home starts with "Nobody", because safe is the default. With the protected setup on, that is the only
choice, as it already refuses permits.

**What we leave out on purpose: "only while I am at home".** A door that opens when you come and shuts when you go tells the
whole street whether you are there. So a home is open or it is not, whether you are in it or away.

## 3. Knocking

The simplest thing, and for most homes enough. At a gate that is not open to you, hold F: "Knock".

- The person who lives there reads: "Somebody is at your door", with the name the visitor goes by here, and two buttons: **Let them in**
  (for one hour) and **Not now**.
- The visitor reads "You knocked", and after half a minute, if the door did not open: "Nobody answers." It is the same line and
  the same half minute whether the person is away, busy or said no, so knocking tells nobody whether you are at home.
- Once a minute at most, and nothing at all from somebody you blocked: to them it is always "Nobody answers."
- **Let me rest** switches knocks off, for good or until tomorrow.

## 4. How a door knows

The rule of the house stays: no server keeps a list of who your friends are.

- **Friends.** A permit gets a third word beside its place and its end: what it allows, `come_in` or `build`. With "Friends"
  your app gives each friend a `come_in` permit by itself, sealed like any note to them, for 30 days, and gives a new one before it
  runs out. A new friend gets one, somebody you unfollow or block has theirs taken back. The friend's app keeps it and shows it at
  your door; the server checks it then, as it does a household permit, and keeps in mind that they may step in for as long as they are in
  the world, in memory only and told to nobody. The signed words change from `hum/permit/v3`
  to v4, with no reading of the old ones (nobody uses the platform yet).
- **An open house.** The home's own row on the server says `open`, set by a request the person living there signed. Apps are told
  which homes are open, and not whose: that a visitor learns there, from the person's name plate if they wear one, from what stands in
  the rooms, or from meeting them. We say so to the owner first, because we cannot promise the opposite.
- **An hour after a knock** is a `come_in` permit for an hour.
- **The server holds the line, not only the app.** An app somebody changed can walk through any wall it draws. The server already checks
  how fast a person moves (`src/relay/handlers/move_check.rs`); with this it also refuses a step into somebody's home without a permit it
  has checked (`home_doors.rs`): they stay where they stood, outside. A permit that stops while its holder is inside leaves them a
  minute to go; then they are stood on the street. The server reads every half minute whether it still works, so a game that never asks
  gains nothing. Whoever drops in from over the roof lands on the street as well. This holds for every home, lived in or empty, also for
  somebody flying low over the gardens, and not yet for the rooms under the deck, where only a home's own lift goes. What truly keeps a room private is section 5: what a guest may not see is never sent to them.

## 5. What a guest sees

They should stand in your real home. So your app makes a **copy to show**: the walls, the finishes, the furniture, the machines, the plants
and the animals, as they are. It is the same copy the home showcase needs ("Walk through" on a card in #showcase, the Your home lane),
made in one place for both.

- **It is built from a list of what may go in**, never by taking things out of a save, so a thing added to the save later stays out by itself.
  Not in it: your name, your key, your home's number, what is in your cupboards, what your screens show, words you typed on a sign, your
  health, your skills, your backpack.
- **A shut room is not in it at all.** Its door is there, and behind the door there is nothing to find.
- **For friends it is sealed.** The server keeps a parcel it cannot open, and the key comes with the permit. Take a permit back and the next
  copy has a new key. For an open house the parcel is open, since everybody may see it.
- **How big**: a furnished homestead's file is 172 KB as text and packs to a tenth of that or so; 256 KB at most. Sent again when you changed
  something and a minute has passed, and not at all for "Nobody" until you gave a permit.
- **A machine in the copy only looks as if it ran.** It makes nothing, holds nothing and gives nothing. Nobody takes anything: that is a rule for
  every server, not a choice.

**What a guest can do**: walk, look, sit, use the doors, the lift and the lamps. A lamp they switch and a lift they call are seen by
everybody there and are as they were when the last guest has gone. **What they cannot**: build, move or take anything, open a
cupboard, or run a machine. Nothing they do is in your home when you come back.

## 6. Asking somebody to go

On a guest's name, or at the panel by your door: **Show out**. They stand at your gate, and the door stays shut for them:

- **a friend's** `come_in` permit is taken back, and your app gives no new one until you choose "Let them in again";
- **at an open house** the server remembers it for a day, in its memory and not on its disk, so that no list of who does not like whom is
  ever kept. Blocking somebody shows them out as well.

They are told: "You were shown out." Not why, and not by whom.

## 7. What is shown elsewhere

- **A small sign by the door**, "Open house, come in", at a home open to everybody, and a small open door at its place on the map of
  homes. Neither says a name. A home open to friends has no sign: only its owner sees, on the panel by the door, that it is.
- **How many came**: a number for you alone, "4 people visited this week", counted by your own app while you are there, never by the server.

## 8. What it costs

- **The server**: one check of a signature at a door; for each open or friends' home one parcel of up to 256 KB, 16,600 homes at most 4 GB if
  every one were open and full, and 20 to 30 KB each is what we expect. One more word in a home's row.
- **A guest's computer: one home in full at a time.** Walking through a neighbour's door works today for whoever holds a permit: the
  home stops being a copy of its kind and is built whole, with doors that open and walls to walk against
  (`src/engine/household_world.rs`, `apply_open`). What is behind them is bare rooms. New are the furniture, the machines and the
  finishes of the copy to show, about as much again as the guest's own home. So a home open to you is built whole when you come within
  30 m of its gate, the nearest one only, and is a copy again when you have gone: ten open houses in a street cost what one does.
  Building it takes a moment, which has to be spread over frames so that nobody feels a jolt at a gate. Both are measured with
  rung 3, before it lands.
- **Giving permits to all friends**: one sealed note of 4 KB for each every 30 days.

## 9. The rungs

1. **Come in without building** (written 2026-12-25). The permit's third word (v4), the Household card's "May build here too" tick, the
   relay's check, the server keeping whoever has none at the gate. Its tests are of the parts and of one real relay with two
   connections; the walk with two games is still to do. Proof: two players, one permit of each kind; the one who may only come in is refused
   every piece, and the same visitor with an app that ignores walls is put back at the gate.
2. **Who may come in**, all three choices, and knocking. Proof: a new friend walks in with nothing pressed; a removed one is stopped; a knock at an
   empty home and at one whose person said no look the same to the visitor, by a test that reads what was sent.
3. **Your real rooms**, with the home showcase's copy. Proof: a home with a marker word in every private place, copied, and the bytes searched for
   the markers; a shut room's things absent from it. And home number 1, once its owner switches it on: a stranger walks in from the
   street and through every room but the shut ones, with the frame rate read outside, at the gate and inside.
4. **Showing somebody out**, the sign by the door and on the map, your own count of visitors.

Rung 1 is worth having alone. Rung 2 is the one people will notice. Homes that are joined (joined-homes.md (planned)) use the same permit: those
who live together hold one of each other's.

## 10. Left open

- **Whether a guest may open your fridge** and be given a meal. Kind, but it takes something out of your home; later, as an offer you make.
- **A party**: an open house for one evening, with its own end. An end to the open choice would do it.
- **Fighting in a home** follows the server's rule for the place, not this choice.
