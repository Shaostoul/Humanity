# Decision briefs: the queued taste calls

> Written 2026-07-07 (final Fable session) so each of these can be green-lit,
> amended, or rejected with one line from the operator instead of being
> re-derived from scratch later. Each brief is: context, options, a concrete
> recommendation, and the first increment an implementing session would ship.
> Nothing here is decided until the operator says so; when a call is made,
> move the decision into the relevant design doc and delete the brief.

**Checked against the code 2026-12-11:** Briefs 2, 4 and 6 had been answered and built, so by
the rule above their bodies moved out to the design docs that own their subjects, with a short
pointer left in each place. Briefs 1, 3 and 5 are unchanged.

---

## Brief 1: Vehicle BAY and zones (replaces "assembler machine" thinking)

**Context.** Today a Vehicle Assembler machine auto-builds vehicles onto a pad
in front of itself (v0.679 pad-lane model). The operator's direction (field
session 3): every machine must justify itself physically; a "bay" is a
dedicated standard-vehicle-sized AREA justified by gravity/safety; it should
select the held vehicle; it ties into hangar / mech-dock ZONES; and a 3D
printer is more physically justified than a magic assembler box.

**Options.**
- A. Keep the assembler machine, rename/reskin it as a bay.
- B. Introduce ZONE as a first-class data concept (a floor rectangle with a
  role: vehicle_bay, hangar, mech_dock, landing_pad) declared in
  `data/machines/home*.ron` beside machines; migrate the assembler's
  spawn-pad + selector logic onto the bay zone; fabrication becomes
  3D printer (makes parts) + bay (assembly site where parts become the
  vehicle).
- C. Full physical assembly simulation (parts placed by hand). Rejected as a
  v1: months of work for little teaching value over B.

**Recommendation: B.** Zones are the missing spatial primitive - the hangar,
mech dock, greenhouse, and future medbay/workshop areas all want the same
"this floor area has a role" concept, so it pays for itself beyond vehicles.
It is infinite-of-X clean (zones are data rows), and it keeps the working
v0.679 job engine: the bay inherits the assembler's AutoRefine/selector code,
only the anchor changes from a machine entity to a zone.

**First increment.** `zones:` list in home.ron (id, role, rect, label) +
loader + renderer outline on the floor + the construction editor draws/saves
them. Second increment: vehicle build UI anchors to the bay zone (the
assembler machine catalog entry is retired), vehicle outputs park in-bay,
Summon targets the bay.

---

## Brief 2: Unified map (one map to rule them)

**Answered 2026-10-20, built from 2026-10-21; moved out 2026-12-11.** The operator accepted one
continuous map (decision 1 of [maps-zoom-to-anything.md](maps-zoom-to-anything.md), "I like your
recommendations, let's keep going"), and Maps increment 1 (commit 9cb165aea,
`src/gui/pages/maps/you_layer.rs`) draws "You" aboard and the mining asteroids where the data puts
them. That document owns the subject.

---

## Brief 3: Studio: chat layers now, streaming pipeline later (feed OBS, do not become OBS)

**Context.** The Studio page is UI-only; the real gap to streaming is
capture -> encode -> RTMP, which is a codec/performance rabbit hole. Operator
wants merged chat layers (HOS + YouTube/Twitch/Rumble) and eventually a real
pipeline for relay + multistream.

**Options.**
- A. Build native capture/encode/RTMP in the app (ffmpeg or gstreamer
  integration). Months, heavy deps, duplicated OBS.
- B. Make HumanityOS the best OBS COMPANION: (1) native Studio page gets the
  HOS channel view (reuse the chat widgets); (2) the relay serves a
  browser-source overlay URL (chat + alerts as a transparent web page) that
  OBS captures - this is how every commercial chat overlay works, and our web
  mirror already renders chat; (3) external-platform chat layers come in as
  read-only merges later (their APIs/IRC), rendered in the same overlay.
- C. Defer Studio entirely.

**Recommendation: B.** It ships value in days (streamers can use HOS chat on
stream, which is also free marketing for the platform), keeps the exe lean,
and loses nothing: if a native pipeline ever matters, the overlay work is
still the front-end for it. The "one cohesive app" rule is satisfied because
the native Studio page remains the control surface; OBS is just the encoder
appliance, like nginx is for the website.

**First increment.** Relay route `/overlay/chat?channel=...` serving a
transparent, auto-scrolling chat page (web mirror CSS, no nav), plus the
native Studio page embedding the HOS channel view and showing the overlay URL
with a copy button.

---

## Brief 4: In-game browser R&D (the non-Chromium call)

**Answered and built 2026-09-16; moved out 2026-12-11.** The operator's direction of 2026-07-05
(our own lightweight browser, not Chromium or CEF) and this brief's recommendation, "the readable
web", were built as `src/web_reader` (commit 9ade33e2a) once the operator asked for all six rungs
of the in-world screens ladder on 2026-09-16. The decision and its reasons, the yearly Servo/Verso
re-check included, live in [readable-web.md](readable-web.md); the in-world monitor surface in
[in-world-screens.md](in-world-screens.md). Amended 2026-09-18 for watching video platforms only:
[embedded-browser.md](embedded-browser.md).

---

## Brief 5: Crew alignment (relay ship vs client homestead)

**Context.** BUG class from field testing: the relay simulates its multi-deck
ship for crew chores while the client renders the flat homestead, so crew
"work" at places that do not exist locally (crew grounded client-side,
v0.681 note). This blocks NPCs feeling real.

**Options.**
- A. Relay learns the client's home layout (client uploads home.ron; relay
  simulates chores against it).
- B. Client-authoritative crew for the HOME (single-player-ish scope), relay
  keeps only shared-world actors.
- C. Leave crew visual-only until multiplayer zones land.

**Recommendation: B for now, A's schema later.** The home is the player's
local world; simulating your own crew locally against the layout you actually
render kills the mismatch class outright and works offline. When shared
stations/colonies arrive, THAT world is relay-authoritative and A's
upload-layout schema applies there. Keeping one chore-site resolver that both
sides use (fed by whichever layout is authoritative in context) prevents a
second drift.

**First increment.** Move chore-site selection into a function over
`MachineHome` + `home_structure` (the layouts the client renders), tick crew
locally in the systems runner, delete the relay chore path for the home.

---

## Brief 6: How long is a day? (one clock for the garden, the body, the air and the sky)

**Answered 2026-09-27 and built the same day; moved out 2026-12-11.** The decision, the
operator's words, the shared world's speed (2026-10-04) and the clock as built are in
[game-clock.md](game-clock.md).
