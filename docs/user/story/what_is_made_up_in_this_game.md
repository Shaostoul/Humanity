# What Is Made Up in This Game

*A teaching game must never teach a made-up thing as a fact. This page lists what in HumanityOS is
made up, so you always know which is which. The story itself is on the page [The Fleet](the_fleet.md).*

## Made up for the story

1. **A mind running on a machine as well as on a brain.** The lifeline, the field lifeline and
   waking in a new body all rest on this. Nobody knows how to do it, or whether it can be done.
2. **The lifeline's reach.** Two supports of one mind would have to stay in close touch, and a
   signal at the speed of light would not even reach the Moon in time. The lifeline reaches a
   light-year, a distance light takes a whole year to cross. Nothing we know of can do that.
3. **The jump.** Craft and motherships in the game cross from one place to another without
   travelling the space between. Nothing we know of can do that either. Real ships between the
   stars would take years or lifetimes.
4. **How fast a respawner works.** It grows an adult body in moments. A real body takes about two
   decades.

## Made up in play

5. **Magic.** Spells such as Fireball, Ice Bolt, Heal and Telekinesis are fantasy. They are marked
   with the word "fantasy" where your abilities are listed, on the Avatar page under Skills.
6. **The fleet's own inventions.** Abilities such as Nano Heal and Energy Shield are made up too,
   even though they sound like technology. Nothing real heals a wound or stops a blow that way.
7. **How brightly the ship's plants glow.** At night the grass beside the streets, and leaves and
   flowers near the town centres, shine in many colors and patterns. Real plants can glow, but
   faintly: since 2024 a petunia that carries a mushroom's genes has been on sale in the United States,
   and it shines a dim green all night.
8. **How lively the aurora is.** Over the game's planets it is brighter, more colorful and farther from the poles
   than real ones, and its storms come far more often.

For the last two, and for fountains and campfires, the game's files hold a second set of numbers, `Real`, as it would be. The guides
[Plant](../creating/plant.md), [Weather and climate](../creating/weather-and-climate.md),
[Effects](../creating/effects.md) and [Tuning numbers](../creating/tuning-numbers.md) say how to choose it.

## Everything else is as real as we can make it

The crops, the water, the air, the power, the food and what it does to your body, the weight you
feel at the rim of a spinning drum, the distances between the stars, and the grain of dust that
hits like a bomb at a starship's speed: all of these follow the real numbers, from sources we can
point to.

**The ship's reactors are a real design that nobody has built.** It is the GTHTR300, from the Japan
Atomic Energy Agency: helium cools the reactor and turns the turbine itself, with no steam between. The
302 megawatts of electricity each one gives in the game is the designers' own figure, on paper. Reactor
cores of this kind have run in Japan and make power in China. A helium turbine that large is the part
nobody has proved yet.

Where the game shows a real skill (growing a tomato, cleaning water, treating a burn), it is meant
to be something you can do where you really live.

If you find something on the real side that is wrong, please tell us on the Bugs page. A wrong fact
in a teaching game is a bug.

## Why this page exists

The project says plainly what it will not build and why, and it says just as plainly what it made
up. That way nobody has to guess which parts of the game they can trust in real life.

*Checked against the game 2026-12-21: every ability named above is a row of `data/abilities.csv`, the spells marked `fantasy` and Nano Heal and Energy Shield `tech`, and the Avatar page's Skills show each one's kind beside its school. The reactors, 2026-12-23: `data/ship_power.ron`, which names its sources. The glowing plants and the aurora, 2026-12-31: `data/plants_visual.ron` and `data/environment/region_kinds.ron`.*
