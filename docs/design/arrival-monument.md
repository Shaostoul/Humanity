# The arrival monument: a newcomer becomes somebody (a plan)

**Status:** planned 2026-12-31; the sealed suit and the square's mirror stand already, the rest does not. **Builds on:** the sealed suit
([bodies-from-bones.md](bodies-from-bones.md), "The helmet"), the cloud ([astral-projection.md](astral-projection.md)), Edit look and the mirrors
([mirrors.md](mirrors.md)), the map on the square's floor ([ship-homes-and-logistics.md](ship-homes-and-logistics.md) 10.4), the stone with the
staff ([claim-staff.md](claim-staff.md)), screens in the world ([in-world-screens.md](in-world-screens.md)).

## What the operator asked for

2026-12-28: "What about deciding what they look like? Maybe arriving at a monument/statue of something with the panel to complete onboarding as a
touchscreen kiosk in the fps game. Third person over the shoulder actually so players get to see their character."

The same night, decided: "I'm still not sure how to transition to choosing what the person looks like. I feel like they should arrive in a sealed
spacesuit with a mirror/black visor so no one can see in. I don't want them to have to choose as soon as they land. That way they're human in-game
but, they don't have a look yet?"

2026-12-29: "we need to add a character customizer to the town square near the map."

## What a newcomer meets

1. **Before the game:** they press Start, and choose the cloud they fly as, or let it be thrown like dice.
2. **They arrive on the square**, and the cloud pours into an empty suit that stands at the monument. From then on they are a person: sealed suit,
   black visor, no face. Nothing is asked of them. They can walk off, and everything in the game works.
3. **When they want**, they take the helmet off: at a screen at the foot of the monument, at any mirror, or on the Avatar page. Then their look is
   made, in Edit look, with the camera before them. "Surprise me" makes one at once; "Later" puts the helmet back on.
4. **The helmet may go back on**, for good if they like. Without a face, no name is shown over them unless they say so.

Nothing waits at a desk: no list of steps, no mark that stays until it is done. What is still open stands on the Avatar page as quiet lines: a look,
a name, the 24 words kept safe.

## In a world of their own (built 2027-01-02)

Until the monument stands, and in a single-player world too, somebody new begins on the same square: at the end of the floor map away from the
ones who arrive on a server, turned to the map, with the ring and its homes before them, at eight in the morning. Before, it was their own kitchen,
a counter at arm's length, in the dark of whatever hour the clock's first second fell on. The spot and the hour are `alone` in
`data/ship/newcomers.ron`; the code is `src/engine/newcomer.rs`. New is whoever has not yet done the first thing their first quest asks, a look
round; after it the game opens at their home as before. What they do first is the quest Around the Ship (`data/quests/getting_started.ron`), eight
things one does in the world, home or no home; nobody has to do any of it, and the line on the floor that shows the way has a switch
(Avatar > Quests).

## The monument

People of all kinds, hand in hand, in a ring round a glowing star: old, young, tall, in a wheelchair, one with four arms of metal. It stands at the end
of the floor map, so that whoever comes sees the whole ship at their feet next. The stone with the claim staff and the fountain belong to the same
place, on its other side.

- **Every arrival adds one tiny star** to the star's light. The server tells the number of people who ever came, which it knows, and nothing about who.
- **Screens round its foot**, eight of them, breast high, tilted. Each computer draws its own player's screen, so two people at one screen each see
  their own, and nobody waits for anybody. A screen opens Edit look where the person stands, as the square's mirror does now.
- **Its people are our own bodies**, made by the character maker with its sliders and poses, in stone: no bought statue, and as real as the people
  who stand before it. One figure is one mesh, kept in the ship's file like other fittings; the far one is a card.

## Not a new page

The screen is Edit look, opened by a machine whose `provides` is the same as the mirror's. What the operator called "complete onboarding" is there
already in other places (who may see you: Settings; the 24 words: the Recovery phrase page; the name: Avatar), so the Avatar page names what is open and leads there.

## Rungs

Each is working and looked at in the game before the next.

| | What | Who and what it needs |
|---|---|---|
| 1 | The mirror on the square: E, and Edit look opens where you stand | built 2026-12-29 |
| 2 | "No look yet" as a state of its own: a new character wears the sealed suit, and their app sends no look | People and clothes: the state, and the dress of a new character |
| 3 | The Avatar page's quiet lines: a look, a name, the 24 words | Play pages, with rung 2's state |
| 4 | Taking the helmet off and putting it on by hand, one key, seen by everybody | People and clothes: the movement |
| 5 | The monument itself and its screens | its figures (People and clothes), its place on the square (Homes and gardens) |
| 6 | The cloud pours into the suit | the flight and the smoke (Effects and street art) |
| 7 | The star grows with every arrival | one number in the server's welcome |

**Cost:** rung 5 at most 0.3 ms on the square, by the far cards and one material for all its stone; rung 7 sends one number once, at the start.
A suit has no face, hair or skin to draw, so a crowd of newcomers costs about half of a crowd in clothes (measured 2026-12-28: eight of them about 1 ms).

**Alone as well:** in a world of your own it is the same place; its star is then as large as it was when the ship's file was made.

## Left open

- How a friend is found among black visors. The suit's trim and the glow behind the visor in the colors of one's own cloud tell people apart; whether
  friends also see the name is the nameplates' rule, as it is now.
- Whether people who played before rung 2 keep their look: yes, whoever has one has one.
