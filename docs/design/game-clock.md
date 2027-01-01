# The game clock: one clock for the garden, the body, the air and the sky

**Status (2026-12-11):** Built 2026-09-27 (commit 3cef4709c, "One game clock: a 24-hour day that is
a setting, an hour that stays an hour (Brief 6)"). The shared world's clock and its admin control
followed on 2026-09-29 and 2026-10-04. Planned and not built: the sky's planets on the game clock
(Maps increment 6, "one sky clock"), and the server clock for offline time in multiplayer.
**Code:** `crates/humanity-systems/src/time.rs` (the clock), `src/gui/pages/settings_time.rs` (its
three settings), `crates/humanity-systems/src/sleep.rs` (the night's hold),
`src/gui/pages/world_clock_admin.rs` and `src/relay/handlers/game_state.rs` (the shared world's
clock). **Data:** none; the clock is three settings in `config.json` (`time_speed`,
`hours_per_day`, `days_per_year`) and one server setting (`world_time_scale`).
**Related:** [farm-clock.md](farm-clock.md) (how the farm steps on this clock),
[offline-progression.md](offline-progression.md) (time away), [decision-briefs.md](decision-briefs.md)
(where this decision was asked), [gravity-and-movement.md](gravity-and-movement.md).

This document is where the decision of Brief 6 ("How long is a day?") now lives. The brief was
moved out of [decision-briefs.md](decision-briefs.md) on 2026-12-11, by that document's own rule
that an answered brief moves into the design doc that owns its subject.

## 1. What it is for

Everything in the world that changes over a day, a season or a year reads one clock: crops,
water tanks, batteries, the body's daily needs, the weather, the sun, the planet's spin and the
seasons. A "game second" is the clock's unit. At the default speed a game second is a real
second, so a day and a night take a real day; one separate setting, the time speed, makes the
whole world run faster together.

Before 2026-09-27 the game had several clocks that did not agree. The world clock ran a
20-minute day (`SECONDS_PER_DAY` 1,200), crops grew at their own speed (10x by default, the
operator's call of 2026-09-20), crop water was billed per real day, the body ran on real
seconds and the drawn Sun on the wall clock. A lettuce ripened in about an hour and a half while
its water was billed as if it took 45 days. Brief 6 laid that out and asked which clock should
win.

### The decision (the operator, 2026-09-27)

Verbatim:

> "The default day length should be 24 hours. Though we want it to be configurable. Like, maybe
> prefer a 20 hour day or 36 hour day. However that shouldn't change how long an hour is unless
> they change the setting that makes stuff happen faster/slower."

So the day is 24 hours by default and its number of hours is a setting; an hour is always an
hour; only the separate time-speed setting makes everything run faster or slower. That matched
none of the brief's three options exactly (below): it is real-length hours with a configurable
day, and one speed control over all of it.

The year was not decided by the operator. `DEFAULT_DAYS_PER_YEAR` is 365 because an agent chose
Earth's year to match real hours (2026-09-27); it is a setting.

### The shared world's speed (the operator, 2026-10-04)

The shared world first shipped at 72x on 2026-10-04 ("Sure, let's do 72x but, make sure there's
admin tools for me to adjust it from inside the app.", quoted in `world_clock_admin.rs`). The same
evening, verbatim:

> "For normal mode, especially for my MMO server, let's have everything be real time, not the
> 72x. That way anyone joining isn't dealing with accelerated death. We'll wait until we have
> everything actually working before we accelerate everything for fast mode."

So a new server's shared world runs at 1x, the same as a new solo game. Its admin can still pick
another speed in Server Settings > Rules of the game > Shared world clock.

### What Brief 6 asked, for the record

The brief (written 2026-09-27, asked before as PRIORITIES "Blocked on the operator" #3) offered:
A, game days for everything (a 20-minute day, the sky on the game clock); B, real days for
everything (the world clock 24 real hours, the real sky); C, both, as the house rule's two modes,
full realism B and simplified A. It recommended C. The answer chose B's real-length hours as the
default and replaced the "simplified A" with the time speed, a dial over the same clock rather
than a second clock. Three pieces of garden work had waited on the answer: the ship's sun
reaching the crops (BUG-090, fixed v0.1397.0), room air and tank water balancing (BUG-092 item 7,
closed by the one clock in v0.1395.0), and the body's share of the garden's nitrogen (not
re-checked for this document). The brief's proposed first increment, scaling a crop's water and
air by its growth speed, became unnecessary when the growth speed was deleted.

What the speeds mean in play (the brief's figures): at 1x a lettuce (45 days) takes 45 real
days and a 12-hour night 12 real hours; at 72x the lettuce takes 15 hours of play and the night
10 minutes.

## 2. How it works

### The model

`GameTime` (`time.rs:37`) holds the whole state:

| Field | Meaning |
|---|---|
| `elapsed_seconds` (f64) | game seconds since the world began: the one number that matters |
| `day_count`, `hour`, `season` | derived from `elapsed_seconds` by `recompute_derived` (`time.rs:108`) |
| `time_scale` | game seconds per real second this frame: the setting, or a hold over it |
| `hours_per_day`, `days_per_year` | the calendar, from Settings (or the host's) |
| `speed_hold` | a temporary speed over the setting: the F11 freeze (0), sleep, a rig's freeze |

The constants (`time.rs:167-212`):

- `SECONDS_PER_HOUR` = 3,600, whatever the day length.
- `EARTH_DAY_S` = 86,400: the unit every per-day number in the data is written in
  (`plants.csv` `growth_days`, litres a day). A crop takes its `growth_days` of these whatever
  the calendar says, because a plant grows by the hour, not by the name of the day.
- Hours in a day: default 24, range 12 to 48 (`clamp_hours_per_day`).
- Days in a year: default 365, range 28 to 1,000 (`clamp_days_per_year`).
- Time speed: default 1 (`REALISTIC_TIME_SPEED`), range 1 to 1,000 (`clamp_time_speed`; a NaN
  gives the default, never a frozen clock). The presets (`TIME_SPEED_PRESETS`): Realistic 1x, A
  day an hour 24x, Simplified 72x, Garden testing 720x. The crate holds each by the key of its
  name (`settings.time.preset.<slug>` in `data/i18n/en.json`), never the English (checked against the
  code 2026-12-15).

A day is `hours_per_day * 3600` game seconds (`seconds_per_day`). Seasons are four equal
quarters of the year, Spring first (`Season::from_day`). `year_fraction` is the smooth annual
phase environment Layer 1 runs on.

### The sun on a day of any length

`solar_hour()` (`time.rs:90`) maps the clock onto a 24-hour dial: noon is 12 however many hours
the day has, so noon of a 36-hour day is 18:00 on the clock a person reads, and the sun is up
the middle half of any day. Everything that follows the sun reads it: solar power
(`solar.rs`), the grow lights' timer and the crops' light (`farming/lighting.rs`,
`farming/step_path.rs`), the weather's warmth, and the planet's spin
(`humanity_core::dev_travel::planet_spin_from_time`, one turn per game day). `solar_hour_at(lon)`
gives the sun's hour at a longitude: the game clock is longitude 0's time, and the home's own
systems read it at the home's longitude (`home_longitude_deg`, published at world load from the
station's orbit; BUG-090, fixed v0.1397.0). `local_hour` spreads a day's hours round the planet
for the clock a person reads.

The station's orbit scales the same way: `humanity_ship::station::orbit::sim_seconds` turns game
seconds into physical seconds so that one game day is one turn of the planet at any day length.

### One tick

`TimeSystem` is registered first in the system runner (`src/engine/sim_boot.rs:121`), so every
later system in the same frame reads this frame's clock. Each tick (`time.rs:508`):

1. If the player left a shared world (`HOST_RELEASE_SLOT`), the clock is theirs again at once.
2. The calendar: the host's 24-hour day while a shared world's host is in charge, otherwise the
   player's Settings (`CALENDAR_SLOT`, which `publish_settings` writes every frame from
   `src/engine/frame_sim_requests.rs:245`).
3. A dev request to jump to an hour (`time_set_hour_request`: the `time` IPC verb).
4. A hold request (`HOLD_SLOT`, from `request_speed_hold`): sleep, the F11 freeze, a rig.
5. The host's clock, if it spoke: the clock is set to it, the jump is added to the rebase total,
   and the host's speed is taken. With no word for 20 s (`HOST_RELEASE_S`) the clock is the
   player's own again, at the host's date (no jump back).
6. `time_scale` = the host's speed while hosted, else the hold, else the setting.
7. A restore from a save (`time_restore_elapsed_request`, from `request_restore_elapsed`).
8. `elapsed_seconds += dt * time_scale`, then `recompute_derived`.
9. Export to the DataStore's `game_time` slot, the rebase total and whether the host is in
   charge. Before v0.324 this export never happened, and every time-dependent system ran on
   Spring at second 0.

The system's own accumulator is authoritative and overwrites the DataStore copy every tick, so
every outside writer goes through a request channel; a direct write to the copy is lost.

The frame's step that the systems receive is the real frame time capped at 0.1 s
(`src/engine/frame_clock.rs`), so a long hitch slows the clock rather than jumping it.

### Who reads which clock

On game seconds, through `time::scaled_dt` (dt times this frame's `time_scale`) or by reading
`elapsed_seconds`:

- crops, their water, health and growth (`farming`), and the farm's own interval clock
  ([farm-clock.md](farm-clock.md));
- the tanks (`plumbing.rs`) and batteries (`electrical.rs`);
- the body's daily needs: hunger, thirst, the waking day's tiredness, waste, urine, starving and
  dehydration, food spoiling; and an illness or a wound running its course (`food.rs:1068`);
- the weather, which changes every 6 to 18 game hours (`weather.rs:222-229`);
- crafting, drones, manufacturing, mining, livestock and passive income (`scaled_dt` since
  v0.663, so a faster clock speeds the whole economy);
- built fires burning their fuel (`construction/fires.rs`, a log lasts 40 game minutes);
- the gameplay sun, solar power, the drawn Sun and Earth's spin, the station's orbit, the HUD
  clock and Day N, seasons and environment Layer 1's year.

On real seconds, deliberately, because the player moves and acts in real seconds (at 72x a held
breath would otherwise last half a real second):

- breath, body heat, a burn's g-load and timed status effects (`food.rs:1068`);
- a summoned vehicle's drive to the player (since 2026-10-04,
  `vehicles::VehicleSystem::tick_routes`; the mining drone's trip, an errand off the map, stays
  on the game clock);
- the player's own movement.

On the wall clock (not the game clock): the other planets' and moons' positions
(`src/engine/frame_clock.rs:65-71`, `src/engine/frame_sky.rs:41`). See section 6.

### Holds: sleep, the freeze, the rigs

A hold replaces the setting until it is let go. Sleep (`sleep.rs`) holds the clock at
`SLEEP_TIME_SCALE` 7,200 for `SLEEP_HOURS` 8, so a night passes in 4 real seconds at any setting
and every system lives through it by its own rules (the clock is never jumped, because a jump
would skip what happens in between). A clock found more than twice one frame's sleeping move past
the wake time was set by something else, such as a save loaded mid-sleep (`CLOCK_JUMP_SLACK_S`,
720 game seconds; BUG-100). Sleep is refused in a shared world, where everyone keeps the
host's time. The F11 panel's "Hold the clock still" is a hold of 0 (`weather_panel.rs:292`), and
the rigs freeze the clock the same way with the `time_scale` IPC verb.

### The shared world

In a server's shared world the host's clock wins (operator decision, 2026-09-29, as recorded in
`time.rs`). The relay keeps `GameWorld::game_time` and `time_scale`
(`src/relay/handlers/game_state.rs:344`), advances it by `dt * time_scale`, and sends a
`game_time_sync` (`time_sync_json`, `:1569`) every 5 s. The game hears it in
`src/engine/net_route.rs` and calls `hear_host_clock`. While hosted:

- the calendar is the host's (`HOST_HOURS_PER_DAY` 24, `HOST_DAYS_PER_YEAR` 365), whatever the
  player's own Settings say, so 43,200 s is noon for everyone;
- between two words the clock runs at the host's speed, so a word finds it where the host is;
- every jump is summed in `REBASE_SLOT`, so a system that keeps absolute stamps (a crop's
  `planted_at`) shifts them by what changed and a crop's age never jumps with the clock.

A new server's speed is `relay::storage::default_world_time_scale()` (1x,
`src/relay/storage/server_settings.rs:276`); the admin changes it live, with no restart.

### Time away

When the game was closed, `save_load::catch_up_world` (`src/save_load.rs:1367`) counts the time
away as real seconds times the player's `time_speed` setting (a hold is not the setting and does
not stretch it), and moves each system on by that, without moving the clock forward to
"simulate" it. Details, the toggle and what is deliberately not advanced:
[offline-progression.md](offline-progression.md).

## 3. Data and modding

There is no data file for the clock. What a person can change, all in Settings and all in
`config.json` beside the executable (plain JSON a text editor can change; it is loaded at
startup, so a hand edit takes effect on the next start):

| Key (`src/config.rs:776-800`) | Default | Range | Changes |
|---|---|---|---|
| `time_speed` | 1 | 1 to 1,000 | how fast the whole world runs |
| `hours_per_day` | 24 | 12 to 48 | hours in a day; an hour stays 3,600 s |
| `days_per_year` | 365 | 28 to 1,000 | days in a year; each season is a quarter |
| `offline_progression` | on | on/off | whether the time away counts |
| `garden_update_s` | 1 | 0 to 3,600 | the farm's interval ([farm-clock.md](farm-clock.md)) |

A value out of range is clamped when the file is applied (`Config::apply_to_gui_state`,
`config.rs:2159-2160`). Per-day numbers in the game
data (`plants.csv` `growth_days`, litres a day) are always in 24-hour Earth days
(`EARTH_DAY_S`), so a modder writes them in real days whatever day length players pick.

The server's `world_time_scale` is a row of the relay's server settings, changed from Server
Settings > ADMIN > Shared world clock or the web Game Admin window
(`web/chat/chat-game-admin.js`).

**The day is kept, and an owner can set it** (2026-12-31): at 72x a world gains 72 days a day, and 1x does not give them back. The
admin action `world.day`, "Set the shared world's day" (`src/relay/handlers/world_date.rs`), says which day it is from now on, at the
same hour. The next meals, the food that lies about and what has failed in the ship's air move by as much as the clock, and every
game moves its own stamps by it (`rebase_total`), so nothing gets older or younger. The fleet's ledger keeps its times.

## 4. Interfaces

- **DataStore slots** (`time.rs`): `game_time` (`Mutex<GameTime>`, the exported clock),
  `time_calendar`, `time_speed_setting`, `time_speed_hold_request`, `time_set_hour_request`,
  `time_restore_elapsed_request`, `host_clock_sync`, `clock_rebase_total`, `host_clock_active`,
  `host_clock_release_request`, `home_longitude_deg`. `insert_slots` puts them in a fresh store.
- **Functions systems call:** `scaled_dt(dt, data)` (a game-clock step), `elapsed_now(data)`,
  `GameTime::solar_hour` / `solar_hour_at`, `local_hour`, `home_longitude_deg`,
  `next_tick_scale` (the headless soak), `host_clock_active`, `rebase_total`.
- **Writers:** `publish_settings` (every frame, `frame_sim_requests.rs:245`),
  `request_speed_hold` (sleep, F11, `verbs.rs:176`), `request_restore_elapsed` (a save load),
  `hear_host_clock` and `release_host_clock` (`net_route.rs`).
- **Dev IPC verbs** (`src/engine/verbs.rs`): `{"time":"6.5"}` jumps to an hour of the current day;
  `{"time_scale":"0"}` holds the clock at a speed.
- **In-app controls:** Settings > Gameplay > Time (`settings_time.rs`), the F11 panel's speed and
  "Hold the clock still" (`weather_panel.rs`), Server Settings > Rules of the game > Shared world clock
  (`world_clock_admin.rs`), and its web mirror.
- **Wire:** the relay's `game_time_sync` message: `game_time`, `time_scale`, `server_time`.

## 5. Rules that must stay true

- **An hour is always 3,600 game seconds**, whatever the day length; the day length only says how
  many hours make a day. Test: `one_clock_tests::the_day_is_its_hours_and_an_hour_is_always_3600_seconds`.
- **The time speed is the only speed-up**, and a hold overrides it until let go. No system keeps
  a private speed multiplier (the crop growth multiplier was deleted for that reason). Test:
  `the_time_speed_setting_drives_the_clock_and_a_hold_overrides_it`.
- **Never pre-multiply dt at the runner.** The runner passes the real step; `TimeSystem` scales
  internally, and a system that wants game time calls `scaled_dt` (doing both double-scales).
- **The derived fields always come from `elapsed_seconds`** (`recompute_derived`, used by every
  writer), so hour, day and season can never disagree with the total.
- **TimeSystem ticks first and exports every tick.** Test:
  `time_system_exports_advanced_game_time_to_datastore`.
- **Outside writers use the request channels**, never the DataStore copy.
- **The clock is never jumped to make time pass.** Sleep runs the clock fast; time away moves the
  systems' stamps. A jump skips what happens in between.
- **What a player watches, reads or waits out with a finger on a key stays on real seconds** (walking, a summoned vehicle's drive, a
  message on the screen, the time between two swings, grass standing up behind a foot, a footprint drying). What the world does runs on its
  clock. The files of the app that read the world's clock stand in `tests/game_clock_lint.rs` with what each reads it for; a new one fails there.
  Tests: that lint, and `vehicles::transit_tests::a_summoned_vehicle_drives_at_its_real_speed_whatever_the_clock_speed`.
- **In a shared world the host's clock, speed and calendar win**, and every jump is recorded for
  absolute stamps. Tests: `the_host_clock_wins_while_joined`,
  `the_host_speed_comes_with_the_host_clock`, `the_host_calendar_comes_with_the_host_clock`,
  `leaving_hands_the_clock_back_at_once`.
- **Seasons follow the configured year.** Test: `seasons_follow_the_configured_year`.
- **A saved clock comes back.** Test: `restore_request_puts_the_clock_back_where_the_save_left_it`.

## 6. Limits and known gaps

- **The other planets' positions follow the wall clock**, not the game clock
  (`frame_clock.rs:65-71`, `frame_sky.rs:41`; 13 places still subtract the J2000 offset
  `946_728_000`). Earth's spin and the Sun follow the game clock, so at a fast speed the days race
  while the planets keep real time. Maps increment 6 is the plan (section 7).
- **A scaffold grows on real seconds while you play, but on game seconds while you are away.**
  The ConstructionSystem adds the real step (`construction/mod.rs:828`,
  `construction.progress += dt`), while `catch_up_world` advances a build by real seconds away
  times the time speed. At 1x the two agree; at 72x a build finishes 72 times sooner when the
  game is closed than while it is open. Found writing this document; not logged as a BUG yet.
- **A stale comment in `time.rs:387-391`** says the relay counts 86,400-second days in
  `relay/mod.rs` (`secs_per_day`). That code names database backup files; the relay's game world
  keeps only seconds, and the shared world's 24-hour calendar is the game's `HOST_HOURS_PER_DAY`.
- **The simplified mode's default is undecided.** The agent's proposal of 2026-09-27 was 72x (a
  day in 20 real minutes, the pace the game had) as the "Simplified" preset, which shipped. The
  default stays 1 because the operator's words fix an hour at an hour "unless they change the
  setting"; making 72 the default for general play (the dual-mode house rule's softened default)
  is the operator's call, and he has not made it.
- **Offline time uses the device clock**, so it only fits single-player homes. Multiplayer needs
  the server clock ([offline-progression.md](offline-progression.md)).
- **Nobody can sleep the night away in a shared world**, by design: the host's time is everyone's.
- **The Time section's words are keyed** in `data/i18n/en.json` under `settings.time.*`
  (2026-12-14); the preset names are keyed from the systems crate's names
  (`settings.time.preset.<slug>`, held by `every_preset_has_its_name`), whose own English the
  crate still carries. Checked against the code 2026-12-14.
- `TimeSystem::sun_direction` and `sun_color` are a simple hour model kept only for the build
  editor's manual sun override; the drawn sky does not use them.

## 7. What is next

Written plans:

- **One sky clock**, Maps increment 6 ([maps-zoom-to-anything.md](maps-zoom-to-anything.md)):
  the wall-clock sites become one `sky_seconds(state)` in `time.rs`, and a lint fails on a new
  `946_728_000` outside the clock module. Not built (2026-12-11).
- **The server clock for offline time** in multiplayer ([offline-progression.md](offline-progression.md)).
- **The farm's rungs 3 and 4** ([farm-clock.md](farm-clock.md)): events between exact long steps,
  then a farm computed only when looked at; with them, the 6-hour and one-day garden intervals the
  operator named.

Suggestions (this writer's, not decided): put the scaffold timer on `scaled_dt` or say in its
code why a build is motion, so play and time away agree.

## 8. Where to look

- `crates/humanity-systems/src/time.rs`: `GameTime`, `TimeSystem`, the constants, the slots, the
  host clock; its tests (`game_time_export_tests`, `one_clock_tests`, `scaled_dt_tests`,
  `sun_override_tests`).
- `src/gui/pages/settings_time.rs`: Settings > Gameplay > Time (test `a_day_reads_in_real_time`).
- `crates/humanity-systems/src/sleep.rs`: the night's 7,200x hold.
- `src/engine/frame_sim_requests.rs:245`: Settings published to the clock each frame.
- `src/engine/frame_clock.rs`: the frame's step (capped at 0.1 s) and the wall-clock sky time.
- `src/engine/net_route.rs`: `game_time_sync` heard.
- `src/relay/handlers/game_state.rs`: the shared world's clock and `time_sync_json`.
- `src/relay/storage/server_settings.rs:276`: `default_world_time_scale` (1x).
- `src/gui/pages/world_clock_admin.rs`: the admin's Shared world clock.
- `src/save_load.rs:1367`: `catch_up_world`, time away on the one clock.
- `crates/humanity-ship/src/station/orbit.rs:67`: `sim_seconds`.
- `crates/humanity-core/src/dev_travel.rs:106`: `planet_spin_from_time`.
