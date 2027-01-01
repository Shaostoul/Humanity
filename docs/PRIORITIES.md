# HumanityOS: Priorities

<!-- planned files: scripts/verify-media-round5.js -->

> **This is the TACTICAL backlog: what is next, right now.** The TOP item of
> TIER 0 is what gets worked on next. If you are picking up work without
> context, read this file first, then
> `data/coordination/orchestrator_state.json` for WHY we got here.
>
> Its strategic, themed, public-facing companion is
> **[ROADMAP.md](ROADMAP.md)** (the same to-do list grouped by theme with
> status badges, rendered on the website from `data/roadmap.json`). Use
> ROADMAP.md for "where are we going"; use this file for "what is the very
> next thing." Keep the two consistent, and regenerate the JSON
> (`node scripts/roadmap-to-json.js`) in the same commit as any ROADMAP edit.
>
> **Update rule:** every session that meaningfully changes scope updates this
> file before ending. Record WHAT COMES NEXT here and WHY in the journal. When
> an arc finishes, retire it: move the block to `docs/history/` with its
> reasoning intact rather than leaving it here looking pending. A shipped item
> still marked open is the most expensive defect this file can carry, because
> the next session rebuilds it.
>
> **Keep it short.** A backlog nobody finishes is a backlog that does not route
> work. Detail belongs in the design doc for that arc; this file carries the
> decision and the pointer.
>
> If a tool or a doc points you at "Active focus" (`just brief` still does), it
> means **TIER 0** below: that section was renamed on 2026-09-20 when the dated
> status blocks were retired.
>
> Current at **v0.1593.0, 2026-12-19** (TIER 0 cut to a short ranked list that day; the blocks it
> held, word for word, are in `docs/history/priorities-archive-2026-12.md`). Older retired blocks live in
> `docs/history/priorities-archive-2026-09-20-to-27.md`,
> `docs/history/priorities-archive-2026-08-to-09.md` and
> `docs/history/priorities-archive-2026-05-to-08.md`.

---

## TIER 0: the next thing to work on

Cut to a short ranked list on 2026-12-19 (the docs condense pass; the operator, 2026-12-18: "Maybe
it'll save tokens and reading time?"). Every block that stood here before, word for word and under
its own heading, is in `docs/history/priorities-archive-2026-12.md`, with every item number. An
item number cited elsewhere ("PRIORITIES item 15") that is not on this page is under its old heading
there.

Strict rank. Take the top item that is not marked CLAIMED. Do not promote anything into this list
without the operator.

### FIRST (2026-12-24, operator): function and security, then pictures

Operator, 2026-12-24: "I want to focus on what's most important functionally/security first." The aim
is the day people are invited to the server. This list outranks the one below it.

Done in v0.1600.0: two people playing together, tested (`just verify-copresence` and `--plots`), and the
crowd (the waiting line, less traffic, a home freed after a month away when the server is full, the stored world).

1. **The recovery program** (it starts before the game): green on GitHub, waits for its try on the operator's PC.
2. **No money in the game:** credits, prices and the trade window go; the game's market will show designs with their build codes.
3. **Security and privacy bugs:** BUG-437: devices with one recovery phrase share one sealed block list
   (2026-12-24); a device added with a link code is still open, a choice for the operator.
4. **Homes for everybody:** 56 more homes by hand-made plans, eight town centres a ring, one list of towns with a code for each
   home and bunk, and a folder for each place (the Places page stands on it).
5. **Pictures:** the townspeople, light, softer stones, chalk and graffiti, colored lines that show
   the way, art that glows in the dark.

Waiting: speed ("If we manage 20FPS I'm happy"), the alien invasion, the coin work.

### Next (2026-12-04, operator): the communication app

Operator, 2026-12-04: "Let's focus on the communication app side of things for now. Since this
will be the most appealing to most people."

1. **Close the call work.** Released in v0.1588.0 (BUG-458, BUG-459, call-audio rung 2, Send my
   log). Open: ONE plugged-in test session with the operator, his phone on USB with `adb logcat`
   (echo cancelling on phone and desktop, the chirp, repeated calls, mute; swipe typing and emoji;
   voice messages' phone checks). Plan: docs/reference/research/2026-12-02-call-audio-quality.
2. **Fix what would stop real people on phones.** All four fixes in v0.1588.0 (BUG-460 to BUG-463);
   proven only by the same adb session as item 1.
3. **Then, in the operator's order: organize and vote, the village server, marketplace polish,
   money.** Calls over TLS 443 live on united-humanity.us since 2026-12-09; every mobile gap's
   status is in mobile-pilot.md. Organisations rung 3 BUILT 2026-12-14 (organisations.md); votes
   are section 8d. Rung 6a (the minute book's rules) is PARKED on refs/heads/park/org-rung-6a
   (127c562b5): finish round 6 from its .claude/handoff/6a-handoff.md, the rules critic's round 7,
   merge; then the store rung (BUG-523) and rung 6b. Simplified by the operator 2026-12-10: no
   minute keeper or volumes in the first build; no new pages.

### The game (PAUSED behind NOW, not dropped)

- **The ship generator** (docs/design/ship-generator.md): rungs 0 and 1 and goals 1 to 3 built
  2026-12-17 and 18 (every size on Maps and full size in the world, their materials, your home on
  a cell of the 1,000,000 module with its home pod and lift; v0.1593.0). Next: the rest of rung 2
  (walking the curved floor, the underside, the other rows), then rungs 3 to 5.
- **Minimum home rung 2** (minimum-home.md section 15): PARKED 2026-12-15 on
  refs/heads/home-data-model (333c92f42), unreviewed; resume from its
  .claude/handoff/home-data-model-rung2.md. The Realistic mode's power, decided 2026-12-15: a
  reactor per section, sized for every home at full load. Check first what the generated-ship
  home of 2026-12-18 already covers.
- **Heat as a ship mechanic** (operator, 2026-12-15; mothership-master-plan.md 1.8): radiators
  and heat capacity as parts players build and repair. Waits for the operator to pick it.
- **The renderer plan, finished** (operator, 2026-12-22: "Let's make sure we have absolutely everything
  we need to make the game look realistic and all kinds of cool not realistic visual effects."):
  `docs/design/renderer-roadmap.md`, section 0 has the true state and the order. It stopped on 2026-11-21
  because this list never named it. First: a model's own metal, gloss and relief, with reflections.
  Teleports, shields, holograms, portals and cartoon looks: `docs/design/visual-effects.md`. All of it is
  to be built ("Let's implement everything. Keep blur off by default."), and every effect stands in a row on
  the first street outside the home.
- **0. The ship and the playable game** (arc C below): life support, the garden, building and
  survival before rendering.
- **1. Environment regions** (environment-fields.md): the rest of the arc BUG-080 opened.
- **2. Clouds**: what remains after the sheets and the brightness fix.
- **2a. The grain at the dusk line**: keep or revert the animated jitter (the operator's call).
- **3b. 8-bit banding**: CLOSED v0.1398.0; increment 5 next.
- **3c. The ship's rooms**: no bounce light, and the sun through shelves.

### Moved to the archive, each under its own heading

Each still holds open items in its own words; read it there before picking one up:
THE RESET'S ORDER (2026-11-16: security, tooling, music); GOAL FOR THE NEXT USAGE RESET (written
music in an open format); BUILT, increments 0 to 4: the headless sim runner
(docs/design/headless-sim-runner.md); NOW (2026-10-24): one task at a time; DONE 2026-10-23/24 and
DONE 2026-10-21/22; THIS WEEK (2026-10-02): playable multiplayer; RESUME HERE (2026-10-10); THE
FIRST HOUR (audit 2026-10-04); IN FLIGHT AT THE USAGE CAP (2026-09-27).

## Blocked on the operator

Not AI work. Listed so a session knows to route around them rather than pick
them up.

1. **Release signing happens on the operator's own schedule.** Recorded here
   only so a session understands why the desktop updater may be offering
   nothing: it trusts signed releases only, and an ineligible one is invisible
   rather than an error. **Do not raise this with the operator** - standing
   rule, CLAUDE.md "Release signing is the operator's to raise, never yours".
   He signs when he decides to; `docs/admin/release-signing.md` is there if he
   asks.
2. **ANSWERED 2026-09-27: the spaceship first, planets after.** Operator: "We
   should focus on the space ship first but, we do need to get farming working
   on the planet too. I imagine the spaceship gardens are a great way to figure
   out all the physics, like the gasses, liquids, etc. to properly account for
   things. Then going to Earth or some other planet might simplify some things
   and complicate others." The ship's closed loops it pointed at are BUILT
   (v0.1377.0 to v0.1384.0, docs/design/ship-life-support.md): greenhouse
   moisture condensed back to the tanks, and CO2 from people and mushrooms and
   O2 from plants as a mass balance through the ship's air. Crop light from the
   ship's real sun direction (the BUG-090 fix) shipped 2026-09-28. Seasons and
   ground farming (Silverdale in data/home_outline.json) come after.
   **Follow-up (asked 2026-09-27):** TIER 0 is all rendering, while the
   spaceship-first answer sent the day's work to arc C (the playable game and
   ship life support). Should arc C rank against TIER 0, or stay a fenced arc
   worked beside it? The operator asked what this meant (2026-09-27 evening);
   explained, with the AI's call to put arc C at the top of TIER 0 to match
   spaceship-first unless he says otherwise.
3. **ANSWERED 2026-09-27: a 24-hour day by default, configurable, with an
   hour that stays an hour.** Operator, verbatim: "The default day length
   should be 24 hours. Though we want it to be configurable. Like, maybe prefer
   a 20 hour day or 36 hour day. However that shouldn't change how long an hour
   is unless they change the setting that makes stuff happen faster/slower."
   So: hours per day is a setting (default 24), the length of an hour is fixed,
   and only the separate time-speed setting makes things run faster or slower.
   **Built (2026-09-27):** one game clock, Settings > Gameplay > Time (time
   speed default 1, hours in a day default 24, days in a year default 365,
   the last the agent's choice); docs/design/game-clock.md says how (Brief 6 moved
   there 2026-12-11), with 72x kept as the Simplified speed. The question as it was asked:
   **One clock or two, for the body and the garden (asked 2026-09-26).** The body
   runs on real seconds, the garden on 20-minute game days at 10x growth, so
   urine is a fraction of a percent of the garden's nitrogen in play, and room
   air (game hours) and tank water (real days) are 72x apart (BUG-092 item 7).
   Choosing one clock, or a slower garden, is a design choice for the
   full-realism and simplified modes.
   **Laid out as one question with a recommendation on 2026-09-27:**
   decision-briefs.md Brief 6 ("How long is a day?"), now in docs/design/game-clock.md.
3b. **Ship and garden decisions raised overnight 2026-09-27** (each with its
   evidence in the doc named; none blocks other work). The three energy
   bullets were merged on 2026-09-27 onto the v0.1384.0 meter's figures; the
   earlier wording is in docs/history/priorities-archive-2026-09-20-to-27.md.
   - **ANSWERED 2026-09-27 (energy).** Operator, verbatim: "For now we can
     base power budget on nuclear reactors and then players can build solar
     and other means of producing electricity. We could track user resource
     usage but, essentially provide unlimited (at least to start) then we
     could figure out how to track a whole fleets worth of supplies because,
     that'll be important once the MMORPG storyline begins once the game is
     ready for release in a couple years." So: the ship's reactor supplies the
     homes, effectively unlimited to start and metered; players can build
     solar and other generation; fleet-wide supply tracking comes later with
     the MMORPG storyline. BUILT 2026-09-27 (docs/design/ship-life-support.md
     section 8): in the default Station-supplied mode every home power island
     is tied to one reactor (KLT-40S class then, 302 MW net of the GTHTR300
     design since 2026-12-23, one for every 500 homes), used
     after the home's own generation and batteries, so nothing sheds; every
     watt-hour drawn and returned is metered per home in f64 and saved
     (`systems::ship_power`, WorldSave `ship_supply`), shown on the Home card,
     the HUD and the Usage meter. Realistic runs on the home's own generation
     and batteries. A Solar Panel blueprint (400 W) offsets the draw one for
     one aboard and powers a planet site, which the reactor never reaches. The
     fleet ledger is next (section 8), not built. The energy questions below
     are superseded by this; kept for the record.
   - **Energy: neither home's budget closes, in either mode**
     (docs/design/ship-life-support.md section 7). Each home now counts what it
     makes at its site (NREL PVWatts for Silverdale: 1.09 kWh a panel a day,
     0.51 in January; the wind turbine 0.11 kWh a day at 2.8% capacity; the
     generator shown apart as a backstop). Family: makes about 11.0 kWh a day
     against 24.0 Station-supplied (13.0 short, about 12 more panels) and 61.8
     Realistic. Solo: 4.45 against 8.6 and 32.8. The questions:
     - How to close the Realistic loop: the home's air at 60%, tighter
       bulkheads between the grow rooms and the home, more panels, or leave it
       to Station-supplied.
     - How to close Station-supplied, now that the water heater, washer and
       tower pumps charge their real daily energy (EIA RECS 2020): more panels,
       a heat-pump water heater, or accept it?
     - Which SITE the loops are for, station or ground (the BUG-090 decision).
     - Whether PLAY should match the meter: each panel still makes about 3.1
       kWh a day in the live sim, 2.8x the site; batteries carry load at night
       since v0.1384.0, but the homes would still brown out.
     - The water heater at the US survey average or at the home's own hot
       water plus standby loss; the outline's conservative December solar; and
       whether to keep a wind turbine that makes 0.11 kWh a day at this site.
   - Whether the homes carry an oxygen electrolyser (about 2.6 kWh a day
     family, 1.3 solo) to close the oxygen shortfall.
   - The family home's mushrooms once its air settles near 675 ppm: a loop
     of their own that hands their CO2 to the greenhouse, fewer racks,
     bigger tent humidifiers, or accept up to about 9% loss
     (ship-life-support.md section 7).
   - Whether the stale-air harm to mushrooms follows the garden's Off /
     Gentle / Realistic setting (as built) or the Ship life support mode, and
     whether a 900 ppm tent setpoint (the humidifiers cannot hold 90% at
     Cornell's 800 in the family home) is acceptable.
   - How to close the Food loops (91% family, 81% solo, since the mushroom
     yields were sourced): more beds, or more blocks per tent.
   - **ANSWERED 2026-09-27: no Wi-Fi crop harm. REMOVED the same day.** Operator:
     "We'll assume no wi-fi crop harm at this time." The FarmingSystem's RF
     drain, the `RfEmitter` component, the machine `rf_emission` field and the
     Wi-Fi-harms-a-grow buildability warning are gone; the router stays as a
     network device, and a test holds that a powered router leaves crop health
     unchanged. He also mentioned
     farmers using copper coils to increase growth (electroculture); a dated
     findings document is being researched before anything goes into the sim.
     The question as it was asked: the v0.620 Wi-Fi crop harm: keep, scale to
     the evidence, make it a setting, or remove
     (docs/reference/findings/2026-09-27-wifi-and-plants.md; no source shows a
     household router harming a garden at the distances plants sit from one).
4. **Clear the old agent worktrees** under `.claude/worktrees/`. Audited
   2026-08-04: none could be cheaply proven redundant, and
   `just clean-worktrees` force-deletes branches and has destroyed
   review-approved work before. Operator-only by standing rule.
5. **Two gameplay questions** from
   `docs/design/playable-assessment-2026-09-19.md` section 7. **Crop growth speed
   is ANSWERED (2026-09-20)**: a growth multiplier separate from the world clock,
   1x / 10x / 100x plus a custom value, shipping at 10x, implemented and tested;
   Tier A item 3 is unblocked. Offline progression was answered on 2026-09-21 as well, and is broader than crops (a toggle on all three modes, applied to crafting too); rung 1 (crops, builds and craft batches, single player) was BUILT on 2026-09-25 and rung 2 (automated machines, the drone, livestock) on 2026-09-27 (v0.1387.0), see `docs/design/offline-progression.md`. Still
   open: what the first ten minutes are. (Pipes ANSWERED 2026-10-04: the real
   material, including paint, made identifiable with colour, labels and stripes;
   research the existing marking standards first. Research DONE
   (`docs/reference/findings/2026-10-04-pipe-marking-standards.md`) and
   increment 1 SHIPPED v0.1454.0: material bodies from
   `data/piping/pipe_materials.ron`, ISO 14726 marker bands from
   `data/piping/marking_schemes.ron`, Simplified/Full in Settings, content taken
   from the machine a line leaves. Next increments: on-pipe text labels and flow
   arrows (ISO 20560-1), GHS pictograms, paint and insulation as a player
   finish, plastics and steels in `ConductorMaterial`, markers at valves,
   branches and wall crossings, separate service heights so different runs do
   not sit inside each other, and checking our own middle bands against the
   printed ISO 14726 Table 3. The data row `pex_half` in
   the old `data/utilities/conduits.ron` is a potable PEX line recorded as copper, which
   contradicts the copper-only-for-drinking-water rule in `crates/humanity-ship/src/conduits.rs`
   (2026-06-25); it goes with the plastics increment.) A third, lower: does multiplayer enforce
   anything, or is it co-operative trust until launch. NOTE that the report's
   question 2 ("do the 3D models ship with the release") is ANSWERED: they do,
   since v0.1322.0.
6. **The two demoted lethal Library guides**
   (`/library#making-water-safe-to-drink`, `/library#keeping-what-you-grew`)
   stay at `sourced` until a human has read them, per the rule the operator
   chose. `curriculum-status.js` enforces it.
   **Added 2026-09-24:** the fire-performance guides on the lethal topic
   `materials_fire_staff` (`/library#fire-staff-materials`, updated, plus the
   new `/library#staff-tubes`, `/library#fire-performance-fuels` and
   `/library#fire-performance-clothing`) are at `sourced` for the same reason.
7. **GitHub branch and tag protection on `main`: NOT for now (operator,
   2026-10-04):** immediate deploys to the live relay suit the dev cycle.
8. **ANSWERED 2026-10-04: donations copy.** The operator: a tax-deductible
   donation goes to the nonprofit at https://www.sponsor-a-can.org/donate/ ; a
   gift to him directly (he receives it, not tax-deductible) goes to
   https://www.patreon.com/Shaostoul "for the time being". Done the same day:
   both are the two "ways to give" cards at the top of the Donate page on both
   clients (`data/donate/routes.json`), each with one sentence saying where the
   money goes and whether it is tax-deductible, and in the FAQ, README, website
   docs and outreach guides. Sponsor-a-Can's 501(c)(3) status checked against
   IRS data: `docs/reference/findings/2026-10-04-sponsor-a-can-tax-status.md`.
   Patreon is the first card, because the page is "Support HumanityOS" and the
   "Fund the work" buttons open it. Still the operator's calls: (a) whether the
   PayPal, Cash App and GitHub Sponsors links he added on 2026-07-13 stay listed
   as "more ways to give directly" now that he named Patreon as the direct link;
   (b) the server's funding goal, "$100,000, Full-time development for 1 year"
   in `data/server-config.json`, which both clients show under the direct-gifts
   heading: it dates from v0.25.0 (2026-03-21) and nothing in the repo shows he
   set or confirmed it (keep, change, or `goal_usd: 0` to hide it; there is no
   in-app editor yet, see "Boot-default config editor" in
   `data/admin/ops_registry.json` planned); (c) answered 2026-12-22: Sponsor-a-Can
   is out of the page and the guides for now (`docs/design/funding.md`). Known
   gap, not Donate's own: the desktop updater swaps only the exe, so an
   auto-updated install keeps its old `data/` (old FAQ, no route cards) and
   only a fresh download gets new data files.
9. **Landing screen 2 hero shot: direction ANSWERED 2026-10-04.** No ship worth
   showing yet, so: start dark on the Milky Way, then a sunrise over a scenic
   place, e.g. from Silverdale, WA toward Mount Rainier. The rig can frame it.
10. **ANSWERED 2026-09-29: keep the self-hosted git mirror.** Reinstalled
   the same day as a pull mirror of GitHub (Forgejo v16.0.5, syncs every 8
   hours by itself; `docs/admin/forgejo-setup.md`). The operator made the
   admin account through an SSH tunnel and set up the mirror.
11. **OPEN, decide before 1 January 2027: is the Tools page's Install button a "covered
   application store" under California's AB 1856?** The act defines one as a program that
   "distributes and facilitates the download of applications from third-party developers"
   and from that date gives it duties (asking the operating system for an age signal and
   passing it to developers). A Tools page that only links distributes nothing; one that runs
   winget facilitates a download, and whether it also "distributes" is not answered by the
   text. Settled by a lawyer, guidance from the California Attorney General, or asking the
   bill author's office. Until decided the button is fine to ship (the act is not in force).
   Detail: `docs/reference/findings/2026-10-19-tools-page-install-launch-and-icons.md`, 2.10.
   Told to the operator once, 2026-10-19.
   **Read again 2027-01-01, the day the act took effect:** more likely outside than inside, not
   settled; a button that opens the maker's own page is clearly outside. Recommended until it is
   clear: that button in place of Install. Waits for the operator's word.
   `docs/reference/findings/2027-01-01-install-button-and-california-app-stores.md`.
12. **DONE 2026-10-22: the file edited and tested by the AI (backup
   `/root/nginx-humanity.bak-20261022`), the reload run by the operator; `/files/<n>` now reaches
   the relay's item page (checked: its og:title).** Was: one
   edit on the VPS after v0.1524.0 (Media renamed Files), 2026-10-20. The AI's
   remote write was refused by the session's safety classifier, so this waits for the operator:
   in `/etc/nginx/sites-enabled/humanity`, change the line `location ~ ^/media/[0-9]+$ {` to
   `location ~ ^/files/[0-9]+$ {` (the block is otherwise the same), then `sudo nginx -t && sudo
   systemctl reload nginx`; until then an item's own address (`/files/<number>`, its link-preview
   page) does not reach the relay. A copy of the config as it was is at
   `/root/nginx-humanity.bak-20261020`. The retired pages (`tools.html`, `media.html`,
   `shared-files.html`, their scripts and `shared/media.css`) no longer need moving by hand:
   `scripts/sync-web-root.sh` removes them on the next deploy (v0.1527.0). Detail:
   `docs/admin/SELF-HOSTING.md`.

---

## Fenced arcs

Cut to a line each on 2026-12-19; the full text of every arc, word for word, is in
`docs/history/priorities-archive-2026-12.md`. Multiplayer comes before arc A (operator,
2026-10-04), and arc A was the operator's pick after the cloud work (2026-09-20).

- **A. In-world screens, the remaining rungs.** Six rungs merged; design in-world-screens.md,
  readable-web.md, media-player.md.
- **B. The frame cost arc, remaining rungs.** Startup done (v0.1518.0, 8.4 s to playable); the
  rest in frame-cost-arc.md.
- **C. The playable game.** The gameplay arc's shipped outline and its unticked list.
- **D. Populate the ship, and seat a dozen.** NOT STARTED; crowd-simulation.md.
- **E. The Library curriculum.** 9 of 143 topics without a document (2026-12-25), and most not yet checked a second time; `just curriculum`.
- **F. Watching things on the in-world monitors.** media-stance.md, embedded-browser.md.
- **G. Realistic fire props, fire, smoke and gases.** fire-props-and-combustion.md.
- **H. Video for social media (the clip maker).** `just clips`, `scripts/clips.json`.
- **I. The Outbox and the unified Inbox.** Planned, designed 2026-11-06.
- **J. Music and the ship's hum.** Planned, designed 2026-11-06.
- **K. The base service and Hardware.** Rung 0 and rung 1 pieces 1a to 1f built 2026-12-15 and
  16; base-service.md.

## TIER 1: hardening before invites scale beyond a known group

**Effectively closed.** Everything code-actionable shipped (fail2ban, watchdog
plus multi-channel alerting, SQLite corruption recovery, crash-loop detection),
and the two decision-gated items were decided by the operator in 2026-05.
Retired detail is in `docs/history/priorities-archive-2026-05-to-08.md`.

Two residuals from the 2026-06-12 security audit, both MEDIUM, neither a launch
blocker:

1. **`/api/send` per-IP rate limit: SHIPPED** (found 2026-12-11). Every request under `/api/`
   takes from its address's allowance for its class, and `/api/send` is in the `bot` class (20 at
   once, 60 a minute): `docs/design/relay-request-checks.md`.
2. **`/api/members` directory opt-out: SHIPPED** (found stale 2026-10-09).
   `src/relay/storage/members.rs` honours `directory: "unlisted"` in
   `profiles.privacy`, and both clients have the switch (web chat-privacy.js,
   native src/gui). Opt-in since 2026-11-03 (BUG-241): only `"listed"` lists.
4. **DONE v0.1470.0 (checked 2026-10-22: no Google STUN anywhere in src/ or web/; calls and
   voice rooms go through the server's own forwarder): Voice told Google the player's IP address
   (found 2026-10-05).** The original finding, for the record: WebRTC asks a STUN server
   for the public address, and every client lists Google's first: native
   src/net/webrtc.rs (~175), web web/chat/chat-voice-rooms.js (~25), and the relay's own
   ICE list in src/relay/turn.rs (~65), which also advertises a STUN at the server's
   port 3478 that nothing listens on (checked on the VPS: no coturn, nothing on
   3478). Fix wanted: a small STUN binding responder inside the relay binary (the
   stun module already builds and parses the messages), the clients told to use only
   their own server's, and Google dropped. Needs UDP 3478 opened on the VPS firewall:
   the operator's call (asked 2026-10-05). Until then the privacy page should say so.
3. **DONE (checked 2026-10-22): Block shipped in v0.1468.0, withdrawable friendship passes in
   v0.1466.0, "who can reach me" in v0.1467.0. The original finding: Blocking a sender (found again 2026-10-04 by the conflict guide's fact
   check; recorded in `docs/accord/conformance_gaps.md`).** Nobody can stop
   another person messaging them: a friendship certificate cannot be withdrawn
   (`verify_friend_cert` is stateless, no revocation), unfollowing does not
   close the message path, a stranger's certless "knocks" allow 20 a day
   (`DM_KNOCKS_PER_DAY`), native chat has no block at all, and web's block list
   only hides messages locally, by name. The Accord requires consent to be
   revocable. Wanted before the shared world opens to strangers: a
   recipient-side deny list the relay enforces at dm_put (kept as the
   recipient's own sealed data where possible, in the certificate pattern),
   certificate revocation (a serial or an expiry in the preimage, with the KAT
   tests updated on both clients), and a Block button on both clients.
5. **P2P groups' metadata is readable by the server that carries them (BUG-261, found
   2026-11-06).** What a group says is sealed; its name (plain text), its member list and each
   message's author and time are not (`src/relay/storage/groups_p2p.rs`). Fix direction: the
   certificate pattern and the groups design's own signed membership held by the members
   (`docs/design/p2p-groups.md`): the name sealed under the epoch key, membership proved by a
   group-signed pass checked statelessly, the author inside the sealed part, times coarsened,
   messages padded. Needs the group object format changed on both apps and the relay together.

---

## TIER 2: big-feature gaps

Real features the system promises but does not deliver on every platform. Weeks
of work each.

**Candidate (suggested to the operator by a member of the public, 2026-10-05; not yet
decided): search from the Websites page's address bar.** Today the address bar takes URLs only.
Suggested: Ecosia as the default engine, and privacy-first defaults like FireDragon or
Brave. Before building: the engine list as a data file the player chooses from, and a
dated findings document on each engine's terms for being queried from inside another
app (the 2026-09-25 site-embed review is the pattern). The embedded Chromium for video
platforms keeps those platforms' players and advertising intact (the 2026-09-18
agreement), so ad-blocking defaults do not apply there.

> **Cross-cutting mandate (CLAUDE.md non-negotiable rule): GUI-first
> configurability.** Every ops and config capability must be reachable in-app,
> not CLI-only. The shipped ops work (alerts, backups, fail2ban, watchdog,
> secrets) is still CLI/SSH, and that is tracked debt. See
> `docs/design/in-app-ops.md`. New features with an ops dimension build their
> in-app control in the same increment.

1. **Web-mirrors-native parity (Track W).** Divergence map and migration order
   in `docs/design/web-native-parity.md`. Native chat is the parent. Steps 1 to 6
   DONE (2026-10-22): message rows with the reactions in the time pill, the
   expanded pill and the right-click menu, the header and composer, the top menu,
   the dead-CSS sweep (and a reaction that cancelled itself on the sender's own
   echo, fixed). Left (the parity doc): DM rows need a working reply before their
   pill; native should offer Pin only where the relay allows it; the rails and
   modals as view modules.
2. **PARKED (operator, 2026-10-22: "Let's avoid working on this for now."). Studio and streaming (Track S).** `docs/design/studio-watch.md` (its first vision moved there from `docs/design/studio-streaming.md` (deleted)). Native
   capture, encode and stream shipped (v0.853 to v0.854), so build the widget on
   web first and mirror once native transport exists. Order: S0 persistent
   session, S1 web studio widget and modal, S2 viewer widgets and modal, S3
   privacy guard (independent, can land early), S4 native mirror.
3. **In-app ops console.** `docs/design/in-app-ops.md`. Slice 1 (System/Health)
   shipped on both clients. The backups panel shipped 2026-10-22 with continuous
   backup (item 12; an in-app "restore on next restart" remains). 2026-10-22/23:
   the action registry (`data/admin/actions.json`, `GET /api/admin/actions` and the
   signed `POST /api/admin/actions/run`, coverage lint), the alert-channels editor
   (continuous backup's alerts go through its file), the federation panel (with
   pause and the channels) and the admin log, on both clients; the Backups panel's
   `/api/admin/backups` is listed in the registry by its route. Remaining: the
   relay-to-system bridge for fail2ban / relay restart / secrets (designed in the
   doc, not built: it installs a sudoers rule and a root helper on the live
   servers), the socket admin messages in the coverage lint, moving the Backups
   panel's actions and the rest of the chat-only actions to run through the
   registry.
4. **Federation activation.** `docs/design/federation-activation.md`. **Checked 2026-12-11:**
   Phase 1 (the native admin UI, v0.722.0, and the admin console's panel), Phase 2 (the per-peer
   allowance, 2026-10-22) and Phase 3 (two relays federated end to end, its test automated in the
   relay battery; live between united-humanity.us and public.guide since October 2026) are built.
   What remains is Phase 4, vetted third-party peers. Fail-closed stays the default.
5. **P2P groups, phases 3 to 5.** `docs/design/p2p-groups.md`. P1 and P2 are
   done on both clients (signed objects, offline-joinable invites, E2EE
   messages, group-as-channel, leave and disband). P3 P2P transport (the relay
   becomes signaling-only), P4 relay-independence (multi-relay signaling plus
   peer-assisted plus TURN: the actual payoff, a group survives a dead home
   relay), P5 serverless discovery (mDNS/DHT).
6. **Privacy follow-ups** from the 2026-08 arc. Checked item by item on
   2026-10-22; the four named here are DONE:
   - Full native inline decrypt and display of encrypted pictures: DONE in
     v0.1476.0 (10k). A picture in a DM, a P2P group or the scratch pad is
     fetched, decrypted on a worker and drawn inline under the click-to-load
     rule, through the one message loop all three share (`chat/attach_view.rs`;
     locked by `a_private_picture_draws_inline_in_a_dm_a_group_and_the_scratch_pad`).
     The web does the same (`chat-dms.js` `privateFileHtml`, the scratch pad
     included).
   - Group-chat attachments: DONE in v0.1476.0 on both apps: a picked, pasted
     or dropped file in a P2P group is encrypted like a DM's. The only plain
     upload left on either app is a public channel's, which is meant.
   - Friendship pass expiry and revocation: DONE in v0.1466.0. Passes are
     withdrawn on Unfollow and on Block (`cert_revoke`), and by design never run
     out: withdrawal replaced an end date (v2 has none).
   - "A native TURN toggle": REPLACED and DONE 2026-10-22 by **How my calls
     connect** (10p, both apps): Private (the default, relay only), Direct, or
     Direct also asking a public STUN server the person picks; each choice
     covers only that person's address. Opening UDP 3478 on the live server,
     which both the relay and the server's STUN need, is the operator's step in
     `docs/admin/call-forwarder.md`.
   What honestly remains: mixnet-class traffic analysis and fundamental limits;
   signing the call setup with the identity key, so a server that altered it
   would be caught (design 7.4 step 4). (Networks that block UDP: TURN over TLS on port 443
   since 2026-12-08, `docs/design/calls-and-voice-rooms.md` section 2.4, covers the case
   voice over the WebSocket was meant for.)
7. **Native voice tail.** The str0m arc shipped voice itself. Remaining:
   per-peer volume / mute / squelch UI, web transmit-mode UI, graceful relay
   restart, and a two-str0m harness in CI. The harness itself exists as lib
   tests on 127.0.0.1 (`relay_only_rig_tests`, and since 2026-10-22
   `call_mode_tests`: a Private and a Direct app through the test forwarder,
   two Direct apps with no relay), run by `just verify`; CI does not build the
   native feature set, so it is not in CI.
8. **Native trade UI completion.** DONE: the page has sent `trade_response`
   and `trade_confirm` since v0.756, and since v0.1433.0 a completed trade
   moves the items (see Tier D above).
9. **Library, the federated file and media catalog.** `docs/design/files-showcase.md` (the plan was `docs/design/library.md` (deleted)).
   The Files engine first (trust-tiered LRU cache, bounded disk by construction,
   identity by content hash), then the Files UI, pin and torrent, perceptual
   dedup, federation aggregation, and folding Tools / Browser / Resources in.
10. **Device mesh.** `docs/design/device-mesh.md`. Your devices back up each
    other and the relay; review every device's system info from any one device.
    Phase A system-info reporting and a My Devices dashboard, B backup
    designation and pull (subsumes the shipped PowerShell stopgap), C restore
    flow, D LAN direct-sync plus mobile members and remote wipe.
11. **Real life and the game kept apart: DONE, another way.** The plan of 2026-06-30 marked every saved
    home and character real or fake. The rule of 2026-07-16 (`docs/design/two-realities.md`: no switch,
    the two kept apart by where you are) took its place, and that is built.
12. **Continuous backup: BUILT 2026-10-22, released v0.1544.0, TURNED ON 2026-10-25**
    (both ways between united-humanity.us and public.guide; the nginx block for
    /api/backup-host/ applied to both; restore drills passed; keys on the PC). WAL shipping inside the relay (`src/relay/backup_stream/`,
    `docs/admin/continuous-backup.md`) to a folder, an S3-compatible bucket or another
    HumanityOS server, sealed with the backup key, RPO about a minute, point-in-time
    restore, in-app Restore drill, PC monthly drill (`scripts/backup-drill-pc.ps1`).
    Next: the PC's monthly drill and alerts (each server needs node and
    data/alert-channels.secrets.json), then an in-app restore-on-restart.
13. **PARKED (operator, 2026-10-22, with streaming). Mobile clients.** Android's key store backend and staying
    connected while closed were BUILT 2026-11-20 (platforms.md rungs A1 and A4); iOS mostly
    needs a build target. The full plan, per platform, in rungs, with the free
    routes ("Let's aim for free.", operator 2026-11-14) and the costs: `docs/design/platforms.md`, and its dated
    finding `docs/reference/findings/2026-11-14-app-distribution-costs.md`.

---

## TIER 3: UX accessibility (the ELI5 mandate)

**Operator, 2026-10-22:** "I like the idea of everything here but, let's only focus on English for
now but, make sure we prep for all the other languages." So: tooltips, the first five minutes,
the WCAG 2.1 AA audit and the glossary on every page, in English, with every new or touched
string going through `data/i18n/` so a translation is data, not code. Queued after the website
chat work (Track W step 3) merges, because both touch the same pages.

The mission requires this layer. Not optional, just sequenced after the
load-bearing work.

1. **A tooltip on every interactive element**, in plain language. Audit pages one
   at a time.
   STATUS 2026-12-16: Chat, Settings, Construction, Server settings and Files are done (every
   word by key, every control hinted; 0ea5cee0e, 30dbc4ca1, d5ef0196f and the commits the journal
   lists). Left, from the budget files on main: inline words 868, unhinted controls 406 of 2,506,
   phone faults 80. Largest next: Studio (103 words, 30 unhinted), Inventory (98, 48), Planet
   tuner (56), Title (44, 18), Relay control (44), Cloud dev (40, 28); phone faults Maps 18,
   Calculator 16, Apps 10, Testing 9. The website's Settings page does not mirror native yet. The
   four corners top bar (docs/design/navigation-redesign.md section 13) is on main through
   902b7b3d2 as an opt-in choice; its rungs 2 to 8 are planned there.
2. **The first five minutes.** A guided tour: identity, seed backup, first
   channel, first message, status, done. The Onboarding page exists but the flow
   needs polish.
3. **Localization expansion.** Five languages today (en, es, fr, ja, zh). Add at
   least ar, hi, pt, ru, de, sw. `data/i18n/` supports it; the work is
   translation, not code.
4. **A full accessibility audit** against WCAG 2.1 AA: written 2026-10-23
   (`docs/design/wcag-audit-2026-10-23.md`); what is left is fixing what it found.
5. **Glossary on every page.** 505 terms in `data/glossary.json` (2026-12-11); web has the
   overlay and native the widget (`gui/widgets/glossary_text.rs`, 2026-10-23,
   docs/design/ui-system.md "The glossary on every page"); what is left is the
   terms marked `[[term]]` on every page.

---

## TIER 4: long horizon

Do not touch these until TIERs 0 to 3 are mostly done. Listed so they are not
forgotten.

1. **LoRa mesh hardware integration.** Needs actual radio hardware on hand.
2. **STARK selective disclosure.** The scaffold exists; circuit design deferred.
3. **AI agent governance.** First-class AI participation is documented in
   `docs/ai/onboarding.md`; as more AI participants connect, Article 14 needs to
   become enforced rules with appeals rather than documented intent.
4. **Distribution beyond GitHub.** The Forgejo mirror exists, BitTorrent and IPFS
   are scaffolded; Codeberg, Software Heritage and a WinGet manifest are pending
   per `docs/admin/distribution-mirrors.md`.
5. **Real-hardware control layer.** Bind a home to real monitoring and automation
   hardware, so the game becomes the control panel for an actual homestead. The
   north star.

---

## Tier criteria: how to decide where something goes

- **TIER 0**: the next thing to work on, strict-ranked, at most a handful of
  items. If TIER 0 has grown a second "current focus" block, that is the signal
  to resolve it back into one order.
- **TIER 1**: "we can invite known people but not unknown people until this is
  done."
- **TIER 2**: "the feature is promised but does not fully work." Multi-week.
- **TIER 3**: "real users can use the app but they need help understanding it."
- **TIER 4**: "nice eventually; do not let it crowd out the load-bearing work."

When adding an item, pick the LOWEST tier it could justifiably go in. Tier-up is
rare; tier-down is normal as things turn out less critical than they felt.

---

## Where the shipped work went

This file lists only what is NOT done. For what shipped, the live sources are
`git log`, the GitHub release titles (unusually descriptive in this repo),
`data/coordination/orchestrator_state.json` `recent_decisions` (the WHY),
`docs/FEATURES.md`, `docs/STATUS.md`, and `docs/history/<date>.md`.

Retired backlog blocks, verbatim and with their reasoning intact:

- `docs/history/priorities-archive-2026-09-20-to-27.md` (the aurora pass, the
  dark clouds, the coast glow, the grain arc's measurements, the page
  snapshots, and the gameplay arc's running account, retired 2026-09-27).
- `docs/history/priorities-archive-2026-08-to-09.md` (the cloud, rosette, perf,
  screens, Library and content arcs, 2026-08-21 to 2026-09-19).
- `docs/history/priorities-archive-2026-05-to-08.md` (the old Active focus stack
  back to the web chat rebuild, plus the settled TIER 0 and TIER 1 entries).

Do not reintroduce a hand-maintained "recently shipped" list here. One rotted to
v0.283.0 while the project shipped past v0.515, and a third competing "what is
done" list is worse than none.
