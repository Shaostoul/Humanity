# The needle that points home, and the flight map (a plan)

**Status:** planned 2026-12-31; rungs 1 and 2 written the same day for the app and the website. **Builds on:** the Maps page ([maps-zoom-to-anything.md](maps-zoom-to-anything.md),
`src/gui/pages/maps/`), the journey in hops ([mothership-master-plan.md](mothership-master-plan.md), 1.23 and 3.14), how range shows
([game-setting-and-intro.md](game-setting-and-intro.md), 3.7).

## What the operator asked for

2026-12-29: "The only right path then is the destination. Which I guess one type are kind of like immutable cardinal directions but for
spaceships? Like Sagitarius A* or Earth or some super distant galaxy that acts like a north pole for the universe or something. Like
Earth can be our true north."

Agreed the same day ("Sounds good."):

- **Ahead** is the destination.
- **Up** is the Sun's north inside a solar system, and the galaxy's north between the stars, so that the Milky Way lies level like a horizon.
- **Earth** is the needle: every ship's screen has one that points home. Earth is a place and not a fixed direction, so the needle turns as
  the ship travels. It is a way home, and not a compass north.
- The fixed axes under it all are very distant galaxies, as for real spacecraft.

## What a person sees

1. **On the Maps page**, in the Solar System and the Galaxy view: when Earth is out of the picture, a small needle in Earth's color at the edge
   points to it, with how far it is from the middle of the map: "Earth: 384,400 km", "Earth: 2.1 light years". Under the distance stands how long
   light takes, "light takes 1.3 s", and no message is faster. A press goes there. With Earth in the picture there is no needle; Earth has its name.
2. **On the pilot's screen**, of the ship's bridge and of every craft: a round view with ahead in its middle and up at its top. On its rim
   stand the destination, Earth's needle and the nearest place to land, each with its distance. What is behind the ship stands on the rim
   with its back turned.
3. **The flight map** is the Galaxy view with the fleet's own voyage on it: the line flown so far back to Earth, the stop the fleet is at,
   the hops still to go with the stops between, and how far the drive is charged. Not a page of its own.

**Not on a ring's floor**, nor on the map close to the ship, which turns with it. A ring turns once in 97 s, so from a street there Earth goes round by 3.7 degrees every second. A needle in the corner
of the eye that never stands still says nothing and makes some people sick. Whoever wants to know looks at a screen, where the ship stands still.

## Words that stay true

- Beyond about a light year nobody sees Earth, and the needle says what it then points at: "the Sun, and Earth beside it". From the nearest
  stars the Sun is still a bright star to the bare eye (magnitude 0.4 at 4.25 light years, from its absolute magnitude of 4.83; to be checked
  against a source before it is said in the game).
- The jump is made up, and the map says so once, where the hops are explained, as the other places do.
- Distances follow the person's units. Times are said in the longest unit that gives a number over one.

## Where its numbers come from

- **Now:** `MapSelf` has the ship's place with Earth's centre at the origin, in metres and f64, every frame (`engine/map_feed.rs`). The needle is
  its opposite direction, seen by the map's camera (`MapProjector`). Nothing new is computed in the engine.
- **The voyage** is data: `data/fleet/voyage.json`, the stars it goes to by their names in the star catalog (`data/stars-map.bin`, which has
  their places), and the rules (how far a jump goes, how long a stop lasts). The stops between are worked out from it. **Where the fleet is** on
  it is the world's: a server keeps its own, a world of your own keeps it in its save, so a fleet of your own can be elsewhere than the big one.
- **Which stop comes next** is the crew's vote, by the votes there are ([organisations.md](organisations.md)), not a button.
- Places are f64 all the way; only the offset from the camera is narrowed (the planet-scale rule).

## Rungs

Each is working and looked at before the next.

| | What | Needs |
|---|---|---|
| 1 | The needle on the Maps page, with the distance and how long light takes, in the app and on the website | written 2026-12-31 (`src/gui/pages/maps/home_needle.rs`, `web/shared/home-needle.js`) |
| 2 | The voyage file, the stop the fleet is at, and the line on the Galaxy view | written 2026-12-31 (`data/fleet/voyage.json`, `src/gui/pages/maps/voyage.rs`, `web/shared/fleet-voyage.js`) |
| 3 | The pilot's round view, as a part of the Maps page that a screen in the world can show | a screen on the bridge (Ships in the game) |
| 4 | The fleet moves: the charge, the hop, the arrival, kept by the server | the vote; the jump's look (Effects) |
| 5 | The sky as it is from there: the near stars stand elsewhere, the Sun is one of them | the star renderer (Light and sky) |

**Budget:** rungs 1 to 3 draw a few lines and words, under 0.1 ms on the page that shows them; rung 4 sends one short line when the fleet moves, and
nothing in between.

**MMO and worlds of your own.** On the big server the fleet leaves the Solar System, and Earth is where the needle points and nobody can go. In a
world of your own, and on private servers, the same needle can be followed home.

## As built (rung 2)

- The first star is Alpha Centauri A, by its catalog name Rigil Kentaurus: 4.3 light years, five jumps of one light year, four stops of a week, as
  the master plan's 1.23 works out. Nobody has decided which star comes first; it is one line in the file.
- The corner's words say where the fleet is, the next star, the jumps and the days left. A press brings the whole way into view.
- `jumps_made` in the file says where the fleet is until rung 4 gives that to the world.
- The website draws its own thirty stars, turned another way than the app's catalog; each finds the file's star by either of its names.

## As built (rung 1)

- The app's needle stands clear of the readouts at the map's foot and of the Find panel, and every name stands clear of it.
- On the Diagram, and on the website's Solar System, distances are drawn compressed, so there it says only "Earth".
- On the website there is none close to a planet, where its map has no directions to other planets.

## Left open

- Whether the Moon and Mars, where people will live, get a needle too. The simplest first: Earth alone.
