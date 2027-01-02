# Game modes: what ships, what is designed, what is missing

> **Audit, 2026-09-15.** Every claim below was checked against code, not docs.
> "Modes" in this project are not one ladder: they are seven independent axes that
> different documents each call a "mode". This file is the map of all seven, so the
> next session does not re-derive it. When you change a mode, update the row here.

**Checked against the code 2026-12-11:** section 2 said "three loose knobs"; there are 18
settings with named levels (`data/gameplay/levels.json`), now listed. Also corrected: a fresh
install's mode is Normal, not Dev; Dev in a shared world no longer edits the ship; Death has an
Off level; the two-timeline merge model is superseded; section 1's line numbers replaced by names.
Sections 4 to 6 and "Should exist, not planned" were not re-checked.

**Checked against the code 2026-12-23:** the seventh axis, Peaceful or Combat (section 7), was built that day with the
rule that nobody steals; section 2 counts 23 settings now.

## The seven axes

A player's situation is the product of seven choices, not one:

| Axis | Question it answers | State |
|---|---|---|
| 1. Powers | What am I allowed to do (cheats, scope)? | **shipped** |
| 2. Difficulty | How hard does the sim push back? | **shipped** as 22 settings with named levels, and server presets; no named solo preset yet |
| 3. Authority | Who owns the world I am in? | offline shipped, shared world wired but never live-tested |
| 4. Custody | Who owns my character's progression? | designed only |
| 5. Engagement | How do I meet each need (grow it, buy it, automate it)? | designed only, zero code |
| 6. Purpose | Why am I in this world (play, learn, practice, prepare)? | **no axis exists at all** |
| 7. Harm | Can a fight hurt people here, and can people hurt each other? | **shipped**, Peaceful or Combat; people's own blows on each other are the next rung |

Axis 6 is the whole gap. Everything under "should exist, not planned" below is an
axis-6 mode.

---

## Decision pending: split the powers axis in two (2026-09-15)

> **Operator question:** "Creative mode and dev mode are pretty much the same
> thing, can you define a clear difference and why it'd be better to keep both
> instead of just simplifying creative into a single dev mode?"

The honest answer is that the current three-rung ladder **conflates two different
axes**, which is exactly why the two modes feel redundant. Separate them and the
difference becomes obvious:

| Axis | Question | Who decides | Scope |
|---|---|---|---|
| **Mode** | Do resources deplete for ME? | the player, freely | personal, affects nobody else |
| **Rank** | What may I touch that OTHERS share? | the server operator | authority, must be granted |

`FreeResources` is purely the first. `DevTools` and `ShipStructureEditing` are
purely the second. Today all three are bundled into one self-selected client-side
setting, which produces a real honesty hole the code already admits to
(`src/gui/pages/settings.rs:3374`): *"in a shared world the relay is the
authority on shared state, so Dev tools keep working for now; per-player
server-enforced permissions are the follow-up when real players arrive."* On a
shared server today, anyone can simply pick Dev and edit the whole ship.
(Corrected 2026-12-11: no longer true. Since ship homes increment 5, Dev mode in a shared world
edits neither the ship's structure nor anything outside its own plot,
`config::ship_editing_allowed`; the settings.rs comment quoted above is gone. Server-side
rank capabilities are still not built.)

**Recommendation: keep two things, but redraw the line.**

- **Mode stays a player setting, and shrinks to what it always really was:**
  Survival (resources deplete) vs Creative (they do not). Both scoped to what
  you own. Nothing here needs server permission because nothing here affects
  anyone else.
- **Dev stops being a mode and becomes a RANK capability.** Whole-ship structural
  editing, entity spawning, teleport and FTL are authority, not preference.

This is not new machinery. The relay already has a **data-driven roles table**
(`src/relay/storage/roles.rs`, schema at `storage/mod.rs:1229`) with per-role
capability columns (`can_stream`, `can_upload`, `can_voice`, `can_image_share`,
`can_file_share`) and five seeded built-ins (unverified, verified, donor, mod,
admin). It has **no build-related capability yet**, so this is adding columns of
exactly the shape that already exists: `can_edit_ship`, `can_spawn`,
`can_teleport`.

It also directly delivers the operator's own requirement from the same message:
*"With the construction editor normal play will have edit area confined to their
default zone. Outside the ship requires dev or some other 'rank' that allows
editing outside homes."* That sentence IS this split. The client-side
`Capability` truth table stays as the local gate; the server-side role becomes
the authority that grants it.

Nothing is lost for solo or self-hosted play: the operator is the owner role and
holds every capability automatically.

**Not yet implemented.** `PlayMode` below is still the shipped reality.

## 1. Powers: Normal / Creative / Dev (SHIPPED)

`src/config.rs` (`PlayMode`), shipped v0.799. The single ladder every cheat
and scope gate hangs off, resolved through a `Capability` truth table rather than
mode comparisons:

| Capability | Normal | Creative | Dev |
|---|---|---|---|
| `HomesteadEditing` (build your own home) | yes | yes | yes |
| `FreeResources` (skip inventory and consumption) | no | yes | yes |
| `DevTools` (the Dev page's inspection tools, the planet tuner, the drafts for developers) | no | no | yes |
| `Cheats` (the Cheats page: spawn, teleport, fly through walls, stock up; the G creature editor; 2026-12-11) | no | no | yes |
| `ShipStructureEditing` (zones, corridors, whole ship) | no | no | yes |

- UI: Settings > Gameplay radio buttons (`src/gui/pages/settings.rs`, `PlayMode::ALL`).
- Honesty: a CREATIVE / DEV tag paints on the HUD whenever the mode is not
  Normal (`src/gui/pages/hud.rs`, the play-mode tag), so screenshots cannot lie.
- Cheats additionally require the `Theme.cheats_enabled` switch (its one control is on the Cheats
  page, docs/design/cheats.md). Both.
- **A fresh install starts in `Normal`** (the operator's decision of 2026-10-04, from
  the first-hour audit; it was `Dev` before). Saved settings keep their mode, and the
  test rigs pin Dev in their sandboxes (`scripts/lib/rig-gameplay.js`). The test
  `a_fresh_install_is_normal_with_progress_kept` in `config.rs` pins the default.
- Multiplayer honesty: in a shared world Dev mode no longer edits the ship's
  structure or builds outside its own plot (`config::ship_editing_allowed`); the
  free materials and local dev tools it keeps there are what the HUD tag owns up
  to. Per-player server-enforced permissions are still the follow-up.

## 2. Difficulty: 22 settings with named levels (SHIPPED), server presets (SHIPPED), the old ladder (SUPERSEDED)

The first knobs, in Settings > Gameplay, were born from an operator field report about being
killed by wolves and dying of thirst too fast: `hostile_wildlife` and `vitals_drain`. Since
2026-11-11 every gameplay setting is a row of `data/gameplay/levels.json` (read by
`src/gui/gameplay_levels.rs`, drawn by `src/gui/pages/settings_gameplay.rs`; nothing in code lists
a setting). The operator, that day: "I feel like we need to provide more than two options for our
gameplay settings. Including just turning settings off completely. Like body heat, illness, etc."
Each setting has named levels, gentlest first, each with a sentence saying what it changes, and a
default that is the softened one; each system turns the saved level id into its own mode, and
`gameplay_levels::understood` fails a test when a level in the file is one its system does not
know. There are **23 settings** in the file today (counted 2026-12-23): the 22 here, and Peaceful or Combat, which is an
axis of its own (section 7):

| Group | Setting | Levels (default in bold) |
|---|---|---|
| Survival | `hostile_wildlife` | **off**, few, normal (the share of each wild pack that spawns) |
| Survival | `attacks` | **off** (2026-12-28), drills, few, normal ([alien-invasions.md](alien-invasions.md) section 6) |
| Survival | `fighting` | **forgiving**, realistic (the same section) |
| Survival | `vitals_drain` | off, slow, **real_time**, fast (points on a 0 to 3 slider) |
| Survival | `body_heat`, `illness`, `animal_care`, `carry` | off, **forgiving**, realistic |
| Survival | `walk_pace` | realistic, brisk, **simplified** (rows of `data/game.csv`) |
| Survival | `animation` | simplified, **realistic** (`personal`: always the person's own, never a server's) |
| Survival | `death`, `mining_drone`, `skill_learning` | off, **simplified**, realistic |
| Survival | `cooking`, `preserving` | **simplified**, guided, realistic |
| Making | `making` (Machine speed) | **simplified** (60 times faster, one number), realistic |
| Making | `slag` (Leftover slag) | **pooled** (a home keeps 500 kg, one number), kept (`personal`: always the person's own, never a server's) |
| Garden | `garden_pests`, `pollination`, `soil_ph` | off, **gentle**, realistic (the share of a loss a crop takes) |
| Garden | `picking` | off, **forgiving**, realistic |
| Garden | `life_support` | **station_supplied**, realistic |

- ~~`home_variant` family / solo, which home design loads.~~ Gone since ship homes
  increment 6 (2026-10-12): the household size was never a difficulty. It belongs to the
  save now, one of its start's households (data/homes/starts.ron), chosen in Settings >
  Gameplay > Where you live (src/gui/pages/where_you_live.rs). Which kind of home you live
  in (a Cabin or a Homestead) is a start, not a difficulty either: it sets how much space you
  hold and how much looking after it needs, never how deep the world runs.

Never built, and superseded by the levels above: `docs/game/difficulty_fidelity_matrix.md` (deleted; see the end of this doc)
defined a five-rung ladder (Baby/Creative, Easy, Medium, Hard, Realistic) mapped to per-system
fidelity levels L0 to L3 across eight domains, through a `FidelityPreset` enum. **No such enum
exists; `grep FidelityPreset src/` is empty.** The per-setting levels are what that ladder was
for.

**Since 2026-11-21, presets exist where axes 2 and 3 meet: a server's gameplay rules**
(`docs/design/server-rules.md`). In a server's shared world every level of Settings > Gameplay
(`data/gameplay/levels.json`) except a `personal` one is the server's: a preset of
`data/gameplay/presets.json` (Forgiving, a new server's and united-humanity.us's, or Realistic)
or Custom. Solo play keeps each person's own levels; a named solo preset (a Forgiving or
Realistic button on Settings > Gameplay itself) is the remaining piece of item H.

Most settings now have an Off level. A world in which no fight hurts anybody is a choice of its own since 2026-12-23,
Peaceful (section 7). One in which nothing at all can go wrong still means turning each setting Off by hand.

## 3. Authority: solo offline (SHIPPED), shared world (WIRED, UNPROVEN)

- **Solo offline** is the default and is real: local `WorldSave`, saves, settings
  and identity on disk, progress persists between sessions (v0.381).
- **One save per world** (ship homes increment 6, 2026-10-12): your own home is
  `saves/offline_home.json`, and each server you play on keeps its own save for you on
  this computer (`saves/servers/`), made fresh from the start you choose there, with only
  your name, look and outfit crossing over (src/engine/save_slot.rs). Which one is live
  follows the pairing made in Characters (Play), never a step out of the shared world.
- **Relay co-presence** shipped its client wiring in v0.472. `copresence_active`
  and `copresence_solo` live on `GuiState`; two clients join the VPS world, stream
  position, and render each other. It has **never had a two-player live test** and
  is paused behind the graphics arc (ROADMAP "Right now" item 3).
- `docs/game/session_modes.md` (offline / host-P2P / join-P2P / dedicated) is an
  **alternate direction, not the plan.** The architecture being built is
  relay-authoritative. That doc carries its own correction banner. Do not build
  from it without a deliberate decision to change direction.
- `docs/design/two_timeline_offline_model.md` (deleted) (marked Accepted: a local timeline
  that is always writable plus a canonical online timeline with explicit merge
  rules) was never built and is superseded: per-server saves are made fresh and
  only your name, look and outfit cross, so nothing from your own world merges
  into a server's (`docs/design/characters-and-servers.md`, "Per-server saves").

## 4. Custody: open / closed / hybrid (DESIGNED)

`docs/design/characters-and-servers.md`, the Diablo II open-vs-closed Battle.net
model, grounded in this codebase. The split invariant is worth memorising: **a
field is self-custodiable if and only if forging it grants no competitive
advantage.** Identity and cosmetics are always self-custodial (seed-derived
Dilithium key, signed `character_v1` object). Progression is owned per server
policy: open trusts the save you bring, closed makes the relay the sole writer,
hybrid runs both lists side by side. Partly pre-built server-side
(`PlayerProgress`, and `handle_game_join` already re-seeds a returning player from
the server row and never from client-sent stats). The first slice on the game side is
built (2026-10-12): per-server saves made fresh, held on the device, not by the server
(characters-and-servers.md, "Per-server saves").

## 5. Engagement: five modes per domain (DESIGNED, ZERO CODE)

`docs/design/engagement-modes.md`: one simulation depth, and the player picks
**per domain** how they meet that need. Direct production / Trade / Automation /
Cooperative / Background. This is the project's stated answer to the accessibility
problem (do not force everyone through electrical engineering; do not shallow the
sim for everyone). `grep -i engagementmode src/` returns nothing. It is entirely
unbuilt, and it is the most load-bearing unbuilt design in the repo.
*Since ship homes increment 6 (2026-10-12) one piece exists as data: each start's
default per domain (data/homes/starts.ron `engagement`; crates/humanity-ship/src/starts.rs `Engagement`,
`EngagementDefaults`), the Cabin's all Background and the Homestead's all Direct. It is
shown in words on each "Choose where you live" row ("Food: free crew meals in the mess
hall."), and nothing simulates by it yet.*

## 6. Purpose: NOTHING EXISTS

There is no axis that answers "why am I in this world". Every mode under "should
exist" below is one.

---

## 7. Harm: Peaceful or Combat (SHIPPED), and nobody steals

### 7.1 His words

The operator, 2026-12-23:

> "Players are disallowed from stealing from each other through the game. Players can't kill players while in peaceful
> mode. Combat mode will be more like Helldivers 2 where accidents and friendly fire happens. Technically we could even
> allow players to shoot, just make everything immortal in peaceful mode. Things can visually break but, not actual air
> leakage or explosive decompression happens."

### 7.2 What each one means

It is one setting, `harm`, in `data/gameplay/levels.json`. The person chooses it for their own world. On a server the
owner chooses it for everybody there. A new world and a new server start Peaceful.

| | Peaceful (the one to start with) | Combat |
|---|---|---|
| A blow or a shot in a fight | Felt, and takes no health. No wound | Takes health and wounds, by the Fighting setting |
| Too many of them | You rest for half a minute, and everybody leaves you alone. Then you go on | You die. What that costs is the Death setting's |
| An attacker who has had enough | Goes back where it came from. It leaves nothing behind | Dies, and leaves what it carried |
| The crew | They can be hurt, and always get well | The same: a fight never takes one of the crew for good |
| Doors and machines | They break, and the crew mend them without being asked | The same today. With the plan's later rungs, what broke waits for repair |
| A hole in the ship | Cannot be made. One that was open when the owner chose Peaceful is closed | Lets the ring's air out |
| Another person's blow or shot, on a server | Seen on the body it hits, and nothing more | Real, friend or not: it takes health, and a weapon opens a wound |

**What still hurts in Peaceful:** hunger, thirst, cold, foul air, illness, a long fall, and the wild animals of a planet.
His words are about people and about damage, so each of these keeps the setting it has. Somebody who wants none of it
turns those Off too.

**Numbers that are judgements,** both in `data/attacks/schedule.ron` (`peaceful`): the rest is 30 seconds, and blows are
forgotten after 90 seconds without one.

**It stands apart from the presets.** Forgiving and Realistic say how deep the world runs, and this says whether people
can be hurt. So a server can be Realistic and Peaceful. No preset may name it (`"apart"` in both files), and changing
the preset leaves it as it is.

**It is said before anybody joins.** The server's card in Characters (Play) names it with the preset ("Peaceful,
Forgiving") and says in a sentence what it means. In a Combat world the word COMBAT stays on the screen, and when an
owner changes it everybody there is told.

**What an attack on a Peaceful server does to walls and air: nothing.** An attack breaks one door inside the ship, the
market's goods door, and the crew mend it. No attack touches a hull, an outside wall or the air in either mode today. The
only thing that makes a hole is the owner's own action (docs/admin/SELF-HOSTING.md), and in Peaceful the server refuses it.

### 7.3 No stealing, in any mode

**What is yours leaves your hands only when you give it or let somebody in.** The server holds this, never a
player's own game, and no setting turns it off.

| Your things | Why nobody can take them |
|---|---|
| Your backpack, boxes, fridge, crops, animals, machines and vehicles, and the pack you leave when you die | They are kept in your own game. The server passes none of them on, so no other game can ask for one |
| Your plot, and what is built on it | The server keeps it. Only you, and whoever has a household permit from you, build there. They take down only what they put up |
| What you give the fleet | You give it yourself, and the fleet's book says so |
| What you drop on purpose (7.6) | It is for whoever picks it up. If nobody does, it comes back to you |
| What you had in your hands when you went down in a fight (7.7) | Others may borrow it until the fight is over. Then it is yours again by itself |

**A household permit is how to share a home.** You sign it for one person, on one server, and can take it back.

- **What a helper builds on your plot is part of your home.** You may take it down, and the materials come to you
  (the operator, 2026-10-05). It is a gift, and the game says so before they build.
- **When a home's boxes, fridge, beds or machines can be shared,** the permit needs words for it: look, use, take. Until a
  permit says "take", nobody takes. This has to be there in the first version that shares any of them.

*There are no trades:* the trade window went with the rest of the game's money on 2026-12-24 ([ship-stores.md](ship-stores.md)).

**Every message a player's game sends about the shared world or their own account says whose things it can change**
(`tests/whose_things_lint.rs`). A new one cannot be added without answering that.

*Known, and not stealing:* the server does not hold backpacks yet, so it cannot check that somebody has what they give.
A changed game could make goods up. It could not take yours. That ends when the server keeps what people carry
([loadouts.md](loadouts.md) section 11).

### 7.4 The rungs

| # | What is built | How we know it works |
|---|---|---|
| M1 | **Peaceful and Combat** (built 2026-12-23): the setting, what an attack does in each, the holes, the server's card, the word on the screen | `in_peaceful_an_attack_hurts_nobody`, `a_fight_on_a_peaceful_server_hurts_nobody`, `a_peaceful_servers_ship_keeps_its_air`, `combat_stays_whatever_the_preset` |
| M2 | **No stealing** (built 2026-12-23): the question every message answers, and telling a helper that what they build is a gift | `tests/whose_things_lint.rs` |
| M3 | **People's blows on each other** (built 2026-12-23, below) | `a_blow_between_people_lands_once_in_each_game`, `a_gun_on_a_server_hits_a_friend_in_its_way`, `aimed_by_hand_a_gun_hits_whoever_is_in_its_way`, `a_person_strikes_another_where_no_wall_is_between`, `a_blow_that_takes_nothing_shows_the_one_struck_nothing` |
| M4 | **Damage that is drawn.** In Peaceful, walls and machines show marks and holes that mend by themselves and let nothing through. In Combat a hole is a hole | The same shots in both: the air falls in one and not in the other |

### 7.5 One person strikes another (M3)

- **The server judges it** as it judges a blow on an attacker (alien-invasions.md, 5d), whether or not an attack is under way:
  near enough, not faster than an arm goes, one ability at a time, on the same storey, and no wall or shut door in between.
  What the blow is worth is the server's own number. What armour stops is counted in the game of whoever is struck.
- **A friend is struck when they are in the way:** nearest, or in front of the creature you swing at. One who stands beside it
  is not.
- **The guard gun aimed by hand stops for nobody,** in either mode: a round hits whoever is in its way. The gun that
  runs by itself still holds its fire for one of ours. In a drill its rounds are paint.
- **Nobody can be hurt for ten seconds** after they come in, come back or wake up again (a judgement; `data/combat/people.ron`).
- **A home is a safe place,** whosever it is: its plot, its garden and the rooms under it. The server does not know what people have
  built there, so it could not tell a wall from an open door. (J) Until it does, nobody at a home loses anything to another person.
- **Whoever cannot be hurt hurts nobody either.** So nobody strikes from safety, out of their garden or just after coming in.
- **Whoever's line drops** is out of it until they are back: no blow lands on the body that stands there.
- **A blow that takes nothing never shakes, reddens or moves the screen of whoever is struck,** so nobody can be pestered
  with it. Everybody else near sees it on their body. Nor does anything come through from somebody you have blocked.
- **What it costs:** a word to whoever stands within 40 m, only when a blow lands, about 80 bytes for each. Of all the
  blows in a tenth of a second a person is told of their own and the eight nearest.
- **The death screen names whoever struck the last blow.** What dying costs is the Death setting's, and nobody can take the pack
  that is left behind (7.3).
- *Taken on trust, until the server keeps what people carry* ([loadouts.md](loadouts.md) section 11): that somebody holds what they say they
  strike with, and has learned the ability they use. And a changed game can walk through a wall, since the server judges how
  fast somebody moves and not where they go. So a changed game can strike harder than its player has earned; not faster,
  not at a home and not in Peaceful.
- *Left out:* the ship's own crew cannot be struck by anybody. They are drawn, and have no health of their own yet.

M4 needs walls that break,
which is alien-invasions.md rung 7 and the ship's sealing ([ship-life-support.md](ship-life-support.md)).

### 7.6 Giving (dropping, picking up and holding out built 2026-12-23; handing over in VR planned)

> "let's make sure people can still give each other stuff freely."

> "We could also allow dropping the weapon. In VR it's just handing over but, we need to appeal to controller and
> keyboard/mouse players." (the operator, 2026-12-23)

Until this day nobody could hand another player a thing. There will be three ways that
end in the same place, and in each the owner acts first. The first two are built. (J) marks a judgement.

| Way | What the owner does | What the other does |
|---|---|---|
| **Drop it** (built) | Holds one key (T) for half a second (J), with the thing in their hand; or presses Drop at it on the backpack's page, for all of that stack | Walks up and presses E |
| **Hold it out** (built) | Faces a person, presses E, and on the card that opens beside them chooses "Give something" (not there for a visitor, who can pick nothing up), then how many and Give | Reads what it is and how worn, and takes it with E, facing the giver, or taps T for no thanks |
| **Hand it over, in VR** | Holds it out, and lets go once the other has hold of it | Takes hold of it |

- **It is the same thing that arrives:** as worn, as good, as charged, and for food as old. Whoever takes it reads that before they do.
- **Nothing is asked in return.** Who may hold something out to you is your own choice (Give, under Who can reach me: friends,
  until you say otherwise). Putting it down for them asks nobody.
- **Nothing comes from somebody you have blocked** (2026-12-25). What they hold out goes back to them without a word to you, and what they put
  down is not there for you: you don't see it and can't pick it up, as you don't see them. Everybody else can. Block somebody while one of
  you holds something out to the other, on this device or another, and it goes back at once. They are not told why. Your game does this, since no
  server knows whom you have blocked ([blocking-and-safe-mode.md](blocking-and-safe-mode.md)).
- **It works the same in Peaceful and in Combat,** and in your own world.

**A dropped thing** lies half a metre ahead of you on the same floor, this side of any wall. Whoever looks at it reads its name,
how worn and how good it is, whether food has gone bad or soon will, and who put it down. What lies in a home is only for
  whoever may come in there (2026-12-25, [who-may-come-in.md](who-may-come-in.md)): nobody reaches it over the fence. It is drawn as a small crate, sack or
barrel, by what it is and how much of it there is, because the game has no models of single items yet.

- **Anybody may take it,** also whoever dropped it. When two press at once, the first the server hears has it and the
  other is told.
- **No slip of the finger.** The key has to be held, and a ring fills meanwhile. A line then says what you dropped. Tapped
  within a minute (J), the same key picks it up again, if nobody else has it and you are still near.
- **What nobody picks up comes back.** After ten minutes (J) it is in its owner's home storage again, with a word to them; if they
  are away, the next time they are on. In your own world only the time you play counts. Nothing is ever lost by dropping it.
- **No heaps.** At most 20 of your things lie about at once, and 200 on a whole server (J). One more sends the oldest home. A server
  takes 300 a day from one person (J).
- **Picked up whole or not at all:** with no room for all of it, it stays where it is, and you are told.
- **Cannot be dropped:** a look from the Wardrobe that is no thing, and later what is lent to you (7.7).
- **On a planet** what you put down is your own world's, as everything there is until other players' ground is shared.

**A thing held out** is a dropped one that only one person can take, and only the two of them hear of it (built 2026-12-23, G2).

- **It costs the other nothing to leave it.** A line on their screen says what it is and who holds it out. Nothing is in their way, and there is no
  button to press.
- **Not taken, it goes back into the giver's backpack:** when either of the two taps T, or after a minute (J).
- **One thing at a time** (J), so nobody's screen fills up. Up to five people can hold something out to the same one.
- **Both stand near each other** when it is held out: three metres, on the same floor. It can be taken from anywhere after that.

**The server holds a dropped thing,** in a row of its own, so exactly one person can have it. Your game puts it aside, and saves it
so, until the server says that it has it; when somebody picks it up, the row goes and a line on their own list comes in one step. Each game
asks for its list when it joins, and does each line once.

**The save is always ahead of the server.** Whenever something has left you or come to you, your game saves at the end of that
frame (about 3 ms) and tells the server nothing until it has. And the server forgets a line that brought you something only
once your game has said that it is saved. So a line cut at any step, or a game that crashed, neither loses nor doubles a thing.
When an older save is put back by hand, the list puts it right as far as it goes: what you have put down since is taken out
of the hand, the backpack or home storage. Until the list has come, a moment after you join, nothing can be put down. So a thing
that is somebody else's by now cannot be put down a second time.

**Tested with whole games and the server's own code** (2026-12-25, `src/engine/giving_together_tests.rs`): two or three people put a thing down and
pick it up, reach for it in the same moment, have no room for it, hold it out, take it back in the moment it is taken, and borrow it in a
fight. Each of these is played again for every word and every save on the way, with the line cut there, or the game stopped, or an older
save put back. At the end every thing is there once, as it was.

It costs a word of about 300 bytes to everybody in that world, when it is dropped and when it is gone. The server judges how far
you are from a thing, not whether a wall is between (your game does), since anybody may take it anyway.

**What is a thing stays in its world, and a look goes along** (the operator's rule of 2026-10-04: a server world starts everybody
fresh, and only the look crosses). Until this rung the whole outfit crossed, so the hammer in your hand at home was in your hand on every
server too, and could have been put down there again and again. Only what the Wardrobe has crosses now.

**What the server writes down about people:** each person's own list (what they put down and picked up, and the day) for 14 days, or
until their game has saved what came, which their data export shows and deleting their account erases. No line says who had the thing before or after, so nobody can read out of it who
gives to whom. While one thing is held out, its row says to whom, for a minute at the most.

Code: `crates/humanity-systems/src/giving.rs` (the rules), `src/engine/giving.rs` (the key, the prompt, the lists, what a block ends),
`src/gui/pages/person_card.rs` (the card of a person),
`src/relay/handlers/lying.rs` and `src/relay/storage/lying.rs` (the server). Checked against the code 2026-12-25.

*What this first part cannot do:* the server does not hold backpacks yet. So a changed game could drop a thing it never had. It makes goods up. It takes nobody's. Rung G5 ends that.

**Controllers:** the game reads none yet ([input-and-key-bindings.md](input-and-key-bindings.md)). Putting down, taking back, picking up,
taking and "no thanks" are two keys, T and E, each a line in `data/keybinds.toml`, so on a controller they are two buttons and
in VR two gestures. Nothing has to be aimed at with a pointer for them, and putting a thing down for somebody needs no more. Only
choosing something out of the backpack to hold out needs the person's card, which is worked with the mouse until pages can be worked with a
controller. The times and counts above are in `data/world/giving.ron`.

### 7.7 When somebody is down in a fight (built 2026-12-23, G3)

> "if players die in combat, other players could pick up a downed players equipment in case of an emergency." (the
> operator, 2026-12-23)

*Our reading, until he says otherwise:* in Combat only, anybody on the same side may **borrow** it. When the fight or the mission is over
it goes back to its owner by itself. So it is never theft, and nobody gains by a friend's death.

- **What:** what was in their two hands: a weapon, a tool, a shield. Not their backpack, their clothes or their armour (J). The game has no
  quick bar for things. Whoever dies on Realistic still leaves a pack behind, which stays theirs alone.
- **How:** each thing lies where they fell. Look at it and press E: it is in your hand at once, and what you held goes into your backpack.
  If that has no room, you are told so and nothing happens. You can borrow two things, one for each hand.
- **What it cannot do:** go into the backpack, a box, a gift or a recipe. No save has it. Hold T, take it off or take something
  else in that hand, and you have let go of it: others can borrow it while its owner is down.
- **It comes back as it was,** however hard it was used (J). Whoever helped with it pays nothing, and nor does its owner. If the owner holds
  something else by then, it is in their backpack.
- **When it goes back:** when the attack or the mission ends; ten minutes after it was taken, if there is none (J); and at once when
  the borrower goes down or leaves. What nobody has borrowed is back as soon as its owner is up. An owner who leaves changes nothing: their own
  game has the thing already.
- **Both are told** who has what and when it is over. The backpack's page writes "borrowed" or "lent" at that hand. What somebody you have
  blocked lies with is not there for you. They can borrow yours, because the server does not know; then you read their name, since it is
  your thing that they have (J).
- **In Peaceful there is nothing to borrow,** because no person and no attack can bring anybody down. Whoever goes hungry or falls
  keeps everything.

**The thing never leaves its owner's save.** The owner's game takes it out of the hand while it is lent, and saves it as if it were there. The
borrower has a marked copy, which no save keeps. The server knows who has what, in memory only (`src/relay/handlers/lending.rs`): when it
stops, every loan is over, and everybody has their own. So a crash or a cut line loses nothing and doubles nothing. After a
welcome each game makes its loans the server's. A changed game could go on using its copy, which is no more than it can do today.

In code: `src/engine/lending.rs` (the hand, the words, the save), `Outfit::borrowed` and `Outfit::lent`
(`crates/humanity-core/src/ecs/components.rs`), and `lend_minutes` in `data/world/giving.ron`.

### 7.8 The rungs of giving

| # | What is built | How we know it works | Waits for |
|---|---|---|---|
| G1 (built 2026-12-23) | **Drop and pick up:** the key, the thing on the ground, the server's row, and how it comes back | One thing and two games: it is only ever in one of them. Both press at once, and one has it. The line is cut at every step, and it is neither lost nor doubled. Nobody comes, and it is back in storage | nothing |
| G2 (built 2026-12-23) | **Hold it out:** E on a person gives Give | What is refused, or not answered, leaves everything as it was. Nobody else can take it, or hears of it | nothing |
| G3 (built 2026-12-23) | **Lent in a fight** | The fight ends with the thing in the borrower's hand, on the ground, in a game that has left: each time the owner has it back | G1 |
| G4 | **Hand it over in VR** | Two hands on one thing, and the first lets go | hands in VR ([vr-tracking.md](vr-tracking.md)) |
| G5 | **The server keeps what people carry,** so nothing can be made up | A game offers what it never had, and is refused | [loadouts.md](loadouts.md) section 11 |

G1 came first: it is the smallest, it needs no page of its own, and G2 and G3 use what it built. Still open: crew who are
seen carrying a forgotten thing away, and things drawn as themselves once items have models.

---

## Planned elsewhere (roadmap, not yet built)

- `[next]` **Real/fake save flag plus real-life-first boot.** Every save's houses
  and characters carry a real or fake flag; the app boots to real life and the sim
  loads only for a fake-flagged save or an explicit opt-in.
- `[planned]` **First Playable guided first day.** `data/quests/tutorial.ron`
  exists; the mode-shaped wrapper does not.
- `[future]` **Disaster Mode.** Aim the disaster / weather / hydrology /
  atmosphere systems at real preparedness, with a location-personalised prep plan.
- `[future]` **Generation-Ship co-op.** A shared life-support habitat where
  selfishness literally collapses the colony. Called "the first mission-shaped
  multiplayer scenario", but there is no scenario mechanism underneath it.
- `[future]` **Armory firing range and arena, combat expeditions, non-LLM tactical
  PvP** driven by self-play. Explicitly gated behind the peaceful survival /
  construction / economy loop working first.
- `[future]` **Boot straight into Play, and VR.**
- Captured, not built: the **turret defense minigame**
  (`docs/game/turret-defense-minigame.md`, 2026-06-13; the `defense_turret` marker
  machine is already placed in `data/machines/home.ron`).

---

## Should exist, not planned

Ranked by value per unit of work. Each names what already exists to build on.

### A. A data-driven scenario format (cheapest structural win)

Generation-Ship co-op, Disaster Mode, the guided first day, a classroom lesson
world and any community challenge are all the same shape: **start conditions,
constraints, goal, difficulty preset**. Today each implies bespoke code. Under
Infinite-of-X, anything that can exist more than once is a data file, so this is
`data/scenarios/*.ron` plus a loader, and it carries five roadmap items at once.
Write this before writing any individual scenario.

### B. Classroom / cohort mode (highest mission value)

The mission is teaching real survival skills. 143 curriculum topics, 46 documents,
six Library gates, a quest engine, guilds and governance all ship or are shipping.
Nothing lets one person run a world for N learners: no roster, no lesson plan, no
visible progress, no assessment. The roadmap's only teacher mention is that a
teacher can add local crops via a data schema. This reuses guilds, quests and the
curriculum rather than needing new simulation, and it is the clearest adoption and
funding story the project has.

### C. AI-citizen play mode (BACKBURNERED by the operator, 2026-09-15)

> **Operator decision:** an LLM-driven AI player is deferred in favour of a
> populated ship. "If we can efficiently simulate 500 simple AI humans in one
> mothership sector that live their lives and actually do stuff throughout the
> ship visually that'd be amazing... Once we have the base framework running
> right, when we add the LLM AI player then it'll work right." The reasoning is
> sound and worth preserving: an LLM agent added to a working crowd framework is
> one more inhabitant, whereas an LLM agent added to nothing is a special case
> that has to invent the whole embodiment layer itself. The architecture is in
> [crowd-simulation.md](crowd-simulation.md); this entry stays here as the rung
> that comes AFTER it.

CLAUDE.md declares AI agents first-class citizens of HumanityOS.
`docs/design/ai_interface.md` bounds AI to explanation, navigation, analysis and
authoring, which is explicitly **not playing**. There is no headless world client
and no action API into the sim, so an AI cannot run a homestead beside you. Two
payoffs: it makes "accounts for all humans and all AI" real rather than
aspirational, and an agent that actually plays finds gameplay bugs that no
snapshot rig or probe sweep can reach.

### D. Spectator / observer, with replay

`docs/design/action_log.md` already defines a canonical action log "used for
deterministic replays" and `docs/design/cosmos-architecture.md` calls out
deterministic playback. Nothing consumes either. A spectator buys teaching (watch
the instructor), streaming (the Studio and Watch surfaces already exist), operator
verification without a second GPU boot (which matters under the one-instance
rule), and bug reports that arrive as a replay file instead of prose.

### E. Peaceful (no-fail) and Hardcore (permadeath), as named choices

Death has been real since v0.745 (you wake in the respawner), with a cost by mode
since 2026-10-04 (`death-and-your-pack.md`: Simplified loses nothing, Realistic
leaves the pack where you fell) and, since the levels of 2026-11-11, an Off level
in which health is held at a floor and you do not die. Hardcore is designed in
`game-setting-and-intro.md` section 4, chosen per character at check-in. Both ends
of that axis should be a deliberate named choice, not an afterthought. No-fail is an accessibility-mission requirement (children, disabled
players, anyone using this as a life tool). Hardcore matters because stakes are
the teaching mechanism. Peaceful has its name since 2026-12-23 (section 7): no fight hurts anybody. A
world in which hunger, cold and falls cannot either is still the Off levels, set one by one.

### F. Co-op, sized for a DOZEN (operator requirement, 2026-09-15)

> **Operator decision:** "For the shared household co-op I immediately have at
> least a dozen people that would want to play on whatever world I do. MMO or
> something more private with only a handful of players. So whatever co-op game
> mode we make has to support at least a dozen."

So the design target is **12+ players in one world**, not the 2-3 the
shared-household framing implied. What that changes:

- **The hosting story already exists.** Host-a-node runs a full relay from inside
  the app (`src/gui/pages/host_node.rs`), one binary, `run_relay()` on a thread.
  A private world for a dozen friends is a friend hosting, and the isolation unit
  is the relay PROCESS, not a world id. The schema has a `world_id` primary key
  (`storage/mod.rs:674`) but exactly one world is ever constructed, and there is
  no in-relay private-world gate on `game_join` beyond the ban list: anyone who
  can identify on the relay can enter the world.
- **Raw fan-out is not the problem.** 12 players at 15 Hz is 2,160 socket-sends
  per second at ~228 bytes, about 493 KB/s of relay egress. That is nothing.
- **What actually breaks first was a real bug, now fixed.** The per-socket
  forwarder was `while let Ok(msg) = broadcast_rx.recv().await`, which treats a
  lagged receiver exactly like a closed channel: the loop ended, the
  `tokio::select!` aborted the read task, and the socket was torn down, evicting
  the user from the game world AND chat. At 2 players the 256-slot buffer is ~8
  seconds of slack so it never fired; at a dozen it is ~1.4 seconds, which an
  ordinary TLS stall exceeds. Fixed 2026-09-15 (post.rs, with three
  tests, the first of which proves the lag condition is real).
- **Still open before a dozen people log in:** game broadcasts go to every
  connected socket including chat-only users, because `RelayMessage::System` has
  no delivery filter; every player spawns at the identical point `[0,1,0]` and
  will stack inside each other; `NEW_ID_MAX_PER_IP` is 5 new keys per IP per hour,
  which will refuse the sixth friend onboarding from one household or VPN; and
  nothing but position is actually networked, so the homestead, machines and
  inventory are private client-local state that cannot be shared or conflict.
- **Players and crowd NPCs are the same pipeline.** A player is an inhabitant
  whose brain is a human. Every piece of interest management, instanced drawing
  and interpolation built for 500 NPCs is what a dozen players need too. See
  [crowd-simulation.md](crowd-simulation.md): this is one arc, not two.

### G. Practice-then-do-it-for-real

`docs/design/two-realities.md` says the real side is the priority and under-built,
and `docs/design/education_model.md` says understanding emerges through action,
consequence and reflection. No loop closes that: learn it in the sim, the app asks
you to do it in real life, you confirm and log it, the real-side tracker updates.
Disaster Mode is the nearest planned thing but it is a prep plan, not a loop. This
is the mode that makes the educational claim falsifiable.

### H. Difficulty presets wired to the shipped levels

See axis 2. Not really a new mode, just the missing wire, and the smallest item on
this page: servers have presets since 2026-11-21; a named Forgiving or Realistic
choice for solo play is what remains.

## Related docs

- `docs/design/server-rules.md`, a server's gameplay rules (presets for the shared world)
- `docs/design/alien-invasions.md`, the attacks that Peaceful and Combat decide about
- `docs/design/engagement-modes.md`, the five per-domain engagement modes
- `docs/design/characters-and-servers.md`, open / closed / hybrid custody
- `docs/design/two-realities.md`, why there is no Real/Sim toggle
- `docs/game/session_modes.md`, an alternate authority model, NOT the plan
- `docs/design/gameplay-loop-map.md`, the tier stack (stale in its current-state half)

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1e9c3e1c5:docs/game/difficulty_fidelity_matrix.md`.

- `game/difficulty_fidelity_matrix.md` (at 1e9c3e1c5): the March 2026 five-rung difficulty ladder (Baby/Creative to Realistic) mapped to fidelity levels L0 to L3; never built.
