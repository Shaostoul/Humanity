# Who may come into your home

A plan (2026-12-25). Rungs 1 and 2, the choice and knocking, are written, and so are showing somebody out and the sign at the gate (from rung 4). None of it has been walked
by two players yet; the rest is not built. **Since 2026-12-31 the line is the house, and every garden is open to walk through** (section 2). It is for one choice every person makes about their home on a server: who may walk
in, which rooms they see, and how somebody at the door asks. The operator wants their own home on the ship "fully unlocked and
explorable" for everybody, so **home number 1 is the first open house**. The list of who decides what gives this choice to the person who
lives there, never to the server's owner and never to a vote.

It builds on the household permits, which exist: [ship-homes-increment-5b-plan.md](ship-homes-increment-5b-plan.md), sections
3.1 to 3.8. Code and data today: `src/engine/household.rs`, `src/engine/household_world.rs`, `src/net/household.rs`,
`src/relay/handlers/shared_build.rs`, `src/relay/handlers/home_doors.rs` (the server's own line at the house),
`crates/humanity-ship/src/indoors.rs` and `src/relay/handlers/home_houses.rs` (where a house stands on its plot),
`src/relay/handlers/home_watch.rs` (the server's own round every two seconds: whoever may no longer be where they are, and what opened),
`src/relay/handlers/home_guests.rs` and `src/relay/storage/home_guests.rs` (the choice: who is told, and what is kept),
`src/engine/home_door.rs`, `src/gui/home_door.rs` and `src/relay/handlers/home_knocks.rs` (knocking),
`src/relay/handlers/home_show_out.rs` (showing somebody out),
`src/engine/home_sign.rs` and `data/ship/open_house_sign.ron` (the sign at the gate),
`crates/humanity-protocol/src/pq_crypto.rs` (`build_plot_permit`), `data/ship/household.ron`.

## 1. What there was before

- **Nobody walks in unless you gave them a permit.** Everyone else was stopped at the edge of the street until 2026-12-31, and
  the home beyond it was only drawn for them (`ship_segments` in `crates/humanity-ship/src/wall_collision.rs`).
- **A household permit is one thing with two powers**: whoever holds it may come in and may build. You cannot let a friend
  look round without also letting them build.
- **You give each one by hand**, to one friend, for 90 days at most.
- **A visitor does not see your home** (still so, until rung 3). They stand in the standard house of its kind: no furniture, no machines, nothing you
  changed but the pieces built on a server.
- **There was no way to knock**, and no way to ask a guest to go but to take their permit back.

## 2. The choice

One line on the Home page, in the Household card: **Who may come in**.

| Choice | What it means | Words under it |
|---|---|---|
| **Nobody** (as every home starts) | only your household: those you gave a permit by name | that only they can walk in |
| **Friends** | and whoever holds a friendship pass from you: the people you follow who follow you back here, and anybody you sent a contact request | that they can look round, take, move and build nothing, and will know where you live |
| **Everybody** | and anyone on this server | the same, and that people will know whose home it is |

The words are `household.who_*` in `data/i18n/en.json`. They promise only what is built.

**Everybody is asked once more before it is on**, in one sentence with two buttons: "People will know that this is your home. Open it
to everybody?"
It is the one choice of the three that tells strangers where somebody lives, so it is never the one a hand lands on by accident.

And under it, for all three, once your real rooms are shown (rung 3):

- **Closed rooms.** The ticks the home showcase has (`home_look::draw_closed`), one list for both: a tick for each room, the bedroom
  and the bathroom ticked to begin with. A closed room's door stays closed for guests, and what is in it never leaves your computer
  (section 5).

**Gardens are everybody's to walk through** (built 2026-12-31), whatever is chosen here. The operator: "I can't hop fences. At this point they
mostly just seem like a waste on a ship where everyone is united in peaceful harmony." So the choice is about the house, and the tick "People may
walk in the garden" that stood here is not built.

- **What the house is** (`humanity_ship::indoors`): every room of a homestead's ground floor that can only be reached through a door of the house or the greenhouse; the
  grass, the beds, the hens' run and the front walk are garden. The server starts with the home dealt to the plot; the person's own app then says
  where their house really stands, as up to 256 boxes on the plot, and again after they build on. It is kept beside the claim
  (`game_houses`) while they are away as well, since a line that went back to the dealt house would tell the street that they left. Nobody is told of it.
- **What stays the household's everywhere on the plot**: harvests, machines, building, lying down in a bed. Nobody takes anything from a garden they walk through.
- **Whoever was shown out** keeps off the garden too, for their day (section 6).
- **In the game** what is drawn on a neighbour's plot stops a body, and the doors into the house are shut to whoever may not come in. The line between
  two gardens is walked over where nothing on it is higher than a step; where a fence or a hedge still stands, it holds you as it looks.

Every home starts with "Nobody", because safe is the default. With the protected setup on, that is the only
choice, as it already refuses permits: turning it on shuts a home that is open.

The choice goes with the person, not with the plot: it comes along when they move house, and whoever gets the old plot starts
with a shut door.

**What we leave out on purpose: "only while I am at home".** A door that opens when you come and shuts when you go tells the
whole street whether you are there. So a home is open or it is not, whether you are in it or away.

## 3. Knocking

The simplest thing, and for most homes enough. At a home that is not open to you the use key knocks: "[E] Knock", from the street, looking in, within
3 m of its gate, or from its garden, looking at the house, within 3 m of that.

- The person who lives there reads: "Somebody is at your door", with the name the visitor goes by here, and two buttons: **Let them in**
  (for one hour) and **Not now**. It is a card at the top of the screen, as a call's is, on whichever page they are, with one chime, and takes
  neither the mouse nor the keys from them: it says which key frees the mouse. It goes by itself after two minutes.
- The visitor reads "You knocked", and after half a minute, if the door did not open: "Nobody answers." It is the same line and
  the same half minute whether the person is away, busy or said no, so knocking tells nobody whether you are at home. The server never
  answers a knock at all; the half minute is counted by the visitor's own app.
- Once a minute at most, and nothing at all from somebody you blocked: to them it is always "Nobody answers."
- After "Not now" you hear no knock of that person for ten minutes.
- **Tell me when somebody knocks**, under the choice in the Household card, switches knocks off; with the protected setup on, nobody's is heard,
  since that setup lets nobody in.

## 4. How a door knows

The rule of the house stays: no server keeps a list of who your friends are.

- **A permit by name** has a third word beside its place and its end: what it allows, `come_in`, `build` (rung 1) or `live` (joined-homes.md, section 5). The signed words
  changed from `hum/permit/v3` to v4, with no reading of the old ones (nobody uses the platform yet).
- **Friends.** Your friends already hold a friendship pass from you, which lets their messages through. The same pass opens your door once
  your home is open to friends: nothing new is given, nothing runs out, and a pass you take back by unfollowing or blocking somebody shuts
  the door for them. The server cannot tell a friend whose homes are open, as it does not know who your friends are. So a friend's app
  shows it the passes it holds, eight at a time (the server reads such a message every two seconds at the most), when it comes into the world and about once a minute after that, and is told which
  of them open a home and where it stands. The answer names the pass by its number, so that no message has a person beside a home. The server
  keeps in mind that they may step in for as long as they are in the world, in memory only and told to nobody.
  - Somebody you sent a contact request holds such a pass too. Their app asks only once they follow you back, but a changed one could ask before.
    The card says so.
- **An open house.** The server keeps the choice beside the home, set by whoever is signed in as the person living there. Apps are told
  which homes are open, when they come into the world and when one opens or shuts, and not whose: that a visitor learns there, from the
  person's name plate if they wear one, from what stands in the rooms, or from meeting them. We say so to the owner first, because we
  cannot promise the opposite.
- **A home that shuts** gives whoever is inside a minute to go.
- **An hour after a knock** is kept in the server's memory only, beside the friends let in: who may step into which home, until when. It ends sooner
  when the visitor leaves the world or the person moves house, and leaves nothing behind on either side. Only whoever knocked at that
  home within two minutes can be let in so: nobody can be sent a door they did not ask for.
- **The server holds the line, not only the app.** An app somebody changed can walk through any wall it draws. The server already checks
  how fast a person moves (`src/relay/handlers/move_check.rs`); with this it also refuses a step into somebody's home without a permit it
  has checked (`home_doors.rs`): they stay where they stood, outside the house. A permit that stops while its holder is inside leaves them a
  minute to go; then they are stood on the street. The server reads every half minute whether it still works, so a game that never asks
  gains nothing; and it goes round every two seconds, so whoever keeps still when their minute is over is stood on the street too. Whoever drops in from over the roof lands on the street as well. This holds for every home, lived in or empty, also for
  somebody flying low over the roofs. Since 2027-01-01 it also holds for the rooms at the foot of a home's lift, 18 m down, because the lowest
  floor's yard and its public lane lie before their door (`ring_plots::PodRooms`): whoever walks in there without leave stays in the yard, and a visit that ends
  there ends in the yard too. Everything over those rooms up to the deck counts with them, so nobody looks in over their walls. What truly keeps a room private is section 5: what a guest may not see is never sent to them.

## 5. What a guest sees

They should stand in your real home. So your app makes a **copy to show**: the walls, the finishes, the furniture, the machines, the plants
and the animals, as they are. It is the same copy the home showcase needs ("Walk through" on a card in #showcase, the Your home lane),
made in one place for both: `HomeCopy` (`crates/humanity-systems/src/home_copy.rs`). It holds the house, its machines and
its plants, without the closed rooms; the animals are still to come.

- **It is built from a list of what may go in**, never by taking things out of a save, so a thing added to the save later stays out by itself.
  Not in it: your name, your key, your home's number, what is in your cupboards, what your screens show, words you typed on a sign, your
  health, your skills, your backpack.
- **A closed room is not in it at all.** Its door is there, and behind the door there is nothing to find.
- **An open house's parcel is open**, since everybody may see it. Nothing in it says whose it is, so nothing in it can prove that its rooms
  are as their owner built them: there a visitor takes the server's word, also in a friend's house that is open to everybody.
- **The server's word alone opens nothing.** The server keeps your choice, and a dishonest one could say "Everybody" where you chose
  "Friends", to be sent your rooms open. So your app also keeps what you chose, on this computer, and sends no more than that. When the choice
  was made elsewhere, on the website or on another computer, the card says that nothing goes from here, with one button to change that.
- **For friends it is sealed** (written 2026-12-25, not on main). The server keeps a parcel it cannot open (`crates/humanity-protocol/src/home_seal.rs`). Each
  parcel has a key of its own, wrapped inside it once for each person who may come in without knocking: whoever holds a friendship pass
  of yours while the home is open to friends, and whoever holds a permit for it, up to 256 people. So nothing has to be sent to them, and
  whoever may no longer come in is not in the next one. It is signed inside, for this server and this address, so that a friend is shown your
  rooms and none that somebody else made up. The server hands it only to somebody whose pass or permit opens the gate at that moment, and
  answers everybody else as if there were none; it goes whenever you choose anew who may come in, and once nobody is left whom it is for. The server
  can tell how large it is and that it is for up to 4, 8, 16 or so people, no more. (Planned at first: a key sent with each permit. This needs no
  sending, and nothing to keep in step.) Somebody let in after a knock sees a plain home of its kind.
- **How big**: a furnished homestead's file is 172 KB as text and packs to a tenth of that or so; 256 KB at most. Sent again when you changed
  something, or when others may come in, and a minute has passed; and not at all for "Nobody" until you gave a permit.
- **A machine in the copy only looks as if it ran.** It makes nothing, holds nothing and gives nothing. Nobody takes anything: that is a rule for
  every server, not a choice.

**What a guest can do**: walk, look, sit, use the doors, the stairs and the lift, and the lamps once a lamp in the game has a switch (none has
yet, at home either). A lamp they switch and a lift they call are seen by everybody there and are as they were when the last guest has gone. **What they cannot**: build, move or take anything, open a
cupboard, or run a machine. Nothing they do is in your home when you come back.

## 6. Asking somebody to go

While somebody is in your home, the Household card names them under "In your home now", wherever you are aboard: **Show out**. They stand on
the street at once, also when they do not move, and the door stays shut to them alone for a day:

- the server remembers it for a day, in its memory and not on its disk, so that no list of who does not like whom is ever kept;
- it goes before everything that would let them in: a permit, a pass, a door open to everybody, a knock. A permit they hold is not taken back,
  only useless for the day; "Take back" is on the same card;
- **Let them come again**, on the same card while you are in the world, ends it sooner. It holds when they leave the world and come back, and when
  you move house, and they are not told where to, not even as your friend, unless that home is open to everybody; it ends when the server starts again;
- a friend who should stay out for longer gets a friendship pass that leaves the door out: one more word in what a pass allows.
  Blocking somebody takes back pass and permit, as before, and your app shows them out when it sees them in your house, so that a home open to
  everybody is not open to them while you are there. In the garden they are left alone: being sent away from one where everybody else walks would
  tell them that you are at home. The server hears that you show this one out, and never whom you blocked.

They are told: "You were shown out. That home is shut to you for a day." Not why, and not by whom.

## 7. What is shown elsewhere

- **A small sign by the gate** of a home open to everybody (written 2026-12-25): a folding board such as a cafe puts out, on the strip before
  the home, with an open door and "Open house. Come in and look around" on both faces. Lit as anything else there is, by the day and by the
  street's lamps. The nearest twelve within 90 m are drawn, so a street of open homes costs what twelve do; its place, its
  size and its colours are `data/ship/open_house_sign.ron`, read live (`src/engine/home_sign.rs`). And a small open door at its place on
  the map of homes: to come, on the Play pages' map, which has `open_homes` to read. Neither says a name. A home open to friends has no sign: only its owner sees, on the panel by the door, that it is.
- **How many came**: a number for you alone on the Household card, "You have seen 4 visitors since you came aboard", counted by your own app
  while you are near enough to see them, written nowhere, and never counted by the server.

## 8. What it costs

- **The server**: one check of a signature at a door; the friendship passes a player's app shows, eight in a message of about
  80 KB, checked once a minute at the most and less often for whoever has more than twenty friends (under 4 KB a second each); for each open or friends' home one parcel of up to 256 KB, 16,600 homes at most 4 GB if
  every one were open and full, and 20 to 30 KB each is what we expect. One more word in a home's row.
- **A guest's computer: one home in full at a time.** Walking through a neighbour's door works today for whoever holds a permit: the
  home stops being a copy of its kind and is built whole, with doors that open and walls to walk against
  (`src/engine/household_world.rs`, `apply_open`). What is behind them is bare rooms. New are the furniture, the machines and the
  finishes of the copy to show, about as much again as the guest's own home. So a home open to you is built whole when you come within
  30 m of its gate, the nearest one only, and is a copy again when you have gone: ten open houses in a street cost what one does (rung 2,
  `household_world.rs` `near_open`; it looks for the nearest once a second).
  Building it takes a moment, which has to be spread over frames so that nobody feels a jolt at a gate. Both are measured with
  rung 3, before it lands.

## 9. The rungs

1. **Come in without building** (written 2026-12-25). The permit's third word (v4), the Household card's choice of what it allows, the
   relay's check, the server keeping whoever has none at the gate. Its tests are of the parts and of one real relay with two
   connections; the walk in the real game is `just verify-open-house`, run 2026-12-25: all ten of its steps passed. Proof: two players, one permit of each kind; the one who may only come in is refused
   every piece, and the same visitor with an app that ignores walls is put back at the gate.
2. **Who may come in**, all three choices (written 2026-12-25: the choice, the server's side, the card in the app and the website's
   Where you live window; and knocking, which only the app shows, for only it has a world to walk in). Proof: a new friend walks in with nothing pressed; a removed one is stopped; a knock at an
   empty home and at one whose person said no look the same to the visitor, by a test that reads what was sent. In the real game: `just
   verify-open-house` (`scripts/verify-copresence.js --open-house`; one game, one scripted neighbour): a shut house stops the game at its door and the garden before it does not (2027-01-01; the gate did before), an open one
   lets it into the house, and a home shut again puts it on the street a minute later.
3. **Your real rooms**, with the home showcase's copy, an open house first and friends' homes after it. How, from the code as it stands on
   2026-12-25:
   - **Sending** (written 2026-12-25, not on main). The owner's app makes the copy with an empty name when the home opens to everybody, looks at
     the home once a minute after that, and sends it, packed, when it changed (`src/net/open_rooms.rs`). The server reads it by the copy's
     own rules and keeps what it read, written anew (`src/relay/home_copies.rs`, `game_home_copies`); it goes when the home is shut or let go,
     by a trigger on the table of homes, so that no way of losing a home can leave it behind. Anybody signed in may ask for it by plot, and
     the answer names nobody. While it is not open to everybody the same copy goes sealed (section 5), and is kept as it came. By web request: the game's line takes 128 KB a message, and a full home may be more.
   - **The walls** (written the same day, not on main). `neighbours.rs` draws every neighbour from its kind's shipped design (`home_variety::design_of`). For the one plot whose copy is
     here (`ShipStructure::shown`) it takes the copy's design, if that fits the plot (`crates/humanity-ship/src/shown_home.rs`), and the colliders and placed lights follow, for they are read from the
     same view. Its own doors join the end of the ship's list of doors, so no other door changes its place in it.
   - **The things in it** (written the same day, not on main) are a second list of machines beside your own (`src/engine/shown_home.rs`): drawn, walked against, and never given to the world's systems
     (no `spawn_home_machine_entity`), so nothing in them runs, holds or gives, by how it is built and not by a rule. Its plants
     are drawn as yours are, from the copy, and grow no further. Its stairs are climbed, and its chairs sat on, as your own are; the chairs stay where they stand. A door its owner locked, and the door of a closed room, stay locked. Its lower deck is not built in a visitor's game, so its lift stands still.
   - **At the gate** (written the same day, not on main): asked for within 30 m, read on a thread, its furniture handed to the card for 2 ms a frame, and its walls made with the homes round you on
     their thread. All of it is put in place in one frame; until then the plain home stands. It stays until you are 90 m away or come near another.
     `just verify-open-house` has the game send its own home, a scripted neighbour show it as hers, and the game walk about in it. To see it without a server: the showcase's `{"shown_home":"r0-34-0"}` puts your own home, but for its closed rooms, on that plot.

   Proof: a home with a marker word in every private place, copied, and the bytes searched for
   the markers; a closed room's things absent from it. And home number 1, once its owner switches it on: a stranger walks in from the
   street and through every room but the shut ones, with the frame rate read outside, at the gate and inside.
4. **Showing somebody out** (written 2026-12-25, ahead of its turn: a door open to strangers needs it), the sign at the gate and your own count of visitors
   (both written the same day), and the mark on the map.

Rung 1 is worth having alone. Rung 2 is the one people will notice. Homes that are joined (joined-homes.md) use the same permit: those
who live together hold one of each other's.

## 10. Left open

- **The outline of a house you changed can be felt out.** A neighbour's home is drawn as it was dealt until you open yours, while the line is where your own
  house stands. Somebody who walks at it from every side can find where that is. Nobody hears more than that, and not who lives there.
- **A cabin built of pieces in a garden** is not part of the house to the server: it is the walls and the door of it that keep people out.
- **Beds and trees in a neighbour's garden** are drawn and stop nobody yet.
- **Whether a guest may open your fridge** and be given a meal. Kind, but it takes something out of your home; later, as an offer you make.
- **A party**: an open house for one evening, with its own end. An end to the open choice would do it.
- **Fighting in a home** follows the server's rule for the place, not this choice.
