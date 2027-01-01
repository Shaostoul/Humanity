# The claim staff: you plant your own staff where you want to live

**Status:** a plan, written 2026-12-31 (Play pages). Nothing of it is built. What it stands on is built: the map on the town square's floor
(`docs/design/ship-homes-and-logistics.md`, section 10.4; `src/engine/floor_map.rs`, `src/gui/floor_map.rs`,
`crates/humanity-ship/src/floor_map.rs`), moving house, and "Take me home" (`src/gui/pages/your_home.rs`, `take_me_home`).

## What the operator asked for

2026-12-28, in the evening:

- "We could make that a dedicated kiosk with some sort of statue or something and a fountain with an excessively elaborate water display. We
  could add a staff that players grab that is infinite and unique to each player. They take the staff and aim at the ground using the staff as a
  pointer."
- "If they wanted to pick it up and move it they could to any free slot."
- On where the staffs come from: "Like the sword in the stone but, unique to each player with infinite swords in the stone."
- On what it gives off: "We could have the staff emit the smoke effect of the astral body."
- On the mark over the home: "A distant location to see your way home." and "It could be a thin pillar of smoke but, I really want it to look like
  the smoke".

## What a person does

1. **Takes it.** A staff stands in a stone at the edge of the floor map. Looking at it: "[E] Take your staff". It gives way in about a second, with
   light rising from the crack, and it is in your hand. The stone is never empty: everybody has their own, and any number of people can pull
   at the same time. It always gives way; nobody is unworthy.
2. **Points.** With the staff in hand, a thin thread of your own smoke and stars runs from its tip to the place on the map you look at. The plot under
   it lights up, and its words stand under the crosshair, as today.
3. **Plants it.** The key that is held today (F, three seconds, or one press with "Press once instead of holding") plants the staff on that plot.
   That is the move that exists, with the same rules on the server: a free home, once a minute. Nothing new is asked of a server.
4. **Sees it.** A small staff stands on the map at your home, and over the home itself a tall thin pillar of your own smoke rises, so the way
   home can be seen from the square: the ring curves up, so a home far round it stands high in view.
5. **Moves it.** Pulling the small staff out of the map puts it in your hand again. Your home stays where it is until the staff is planted
   somewhere else. Walking off the map puts an unplanted staff back.

Whoever has no staff in hand can still choose as today, by looking at a plot and holding the key. The staff is never in the way of a person who
cannot aim, and the page Your home keeps its own map.

## While homes are closed

Most servers' homes are closed for now (`data/server/homes.ron`, `open`). Then the stone says so, "Homes open later", and nobody draws a staff
they cannot plant. The server's owner, who can have a home before everybody else (section "the owner's own home" of question 20 in
ship-homes-and-logistics.md), is the one exception: for them the staff may be planted on any free home that is not kept aside.

## Who sees what

A staff that is unlike all others, standing on a map, would tell everybody who lives where. So:

- **On the map** only you see your own staff. Everybody else sees the plain light that a taken home has today.
- **The pillar** is seen by you, and by nobody else. Friends whose homes are open to you may be added later, by the friendship passes that already
  open their doors (`docs/design/who-may-come-in.md`, section 4), never by a list on the server.
- **In your hand** everybody near sees the staff, as they see your clothes: it says who holds it and not where they live. The thread to the map is
  drawn for the holder alone, or a bystander could read the plot off it.
- Nothing new is sent or kept. Where the staff stands is where your home stands, which the server already tells you alone.

## How each staff is its own

Made from the player's own public key, like their sun on the map (`data/player_suns.ron`), so it needs no choice and no storage: the head's shape (one
of a handful, each a data row), the wood or metal, the bands, and the two colors of the smoke. Somebody who has chosen a cloud for their astral body
(`docs/design/astral-projection.md`) has that cloud's colors and stars instead. What a staff can be made of is a file, `data/claim_staff.ron`:
shapes, materials, sizes, the thread, the pillar and every time and distance above, read again when it is saved.

## Rungs

Each is working and looked at in the game before the next.

| | What | Needs |
|---|---|---|
| 1 | The pillar over your own home, for you alone, while you stand in the square and for as long as "Take me home" leads you | an effect file, `home_pillar.ron`; the far form below |
| 2 | The staff itself: its file, its look from the key, in the hand | the hand pose of a long tool (People and clothes) |
| 3 | The stone with its staff, taking it and putting it back | a model of the stone; a machine whose `provides` is "claim_staff" |
| 4 | Pointing and planting, the small staff on the map, pulling it out | `floor_map.rs`: `look`, `Hold` |
| 5 | The monument and the fountain round the stone | the arrival monument's own plan; Effects and street art |
| 6 | Other people see the staff in your hand | one flag in the position message, no key and no plot |

The pillar comes first because it is useful without the rest: it is the "distant location to see your way home" for everybody who has a home.

## The pillar, near and far

It is the astral smoke (`src/renderer/smoke.rs`), not a beam of light, and it must cost next to nothing at a distance:

- **Near** (under about 60 m): the smoke itself, one trail that rises from the roof and turns slowly, lit from inside so that it is seen at night.
- **Far**: two crossed cards with the same smoke painted on them, as wide as it takes to stay at least two pixels wide. On the ring the far end of a
  pillar 120 m tall leans with the floor it stands on, so it is placed by its own plot's up, never by the viewer's.
- It fades out over 4 s once you are home and comes back when you leave, and it is never drawn indoors, where it could only be seen through walls.

**Budget:** 0.15 ms a frame for the near form and 0.03 ms for the far one, one pillar at a time; 0 bytes sent. With Reduce motion on it stands still.

## Left open

- The name of the thing in the other languages is the Translator's.
- Whether the staff may be carried away from the square. Until somebody asks for it: no, it goes back into the stone.
