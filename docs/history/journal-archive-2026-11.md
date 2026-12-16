# Orchestrator journal archive -- 2026-11

Decisions rotated out of `data/coordination/orchestrator_state.json` (oldest first within each batch; newest overall is in the live journal). Source of truth for "why we did X" once it ages past the live tail. See also git log + the GitHub releases.

## 2026-11-01

**Decision:** Calls do not pass quiet hours by default; only people the person adds to an always-allow list get through, and the quiet-hours control explains this (operator decision for notifications rung 3).

**Why:** Operator, verbatim: "I like the default being calls don't go through on quiet hours unless I specifically add users to the always allow list. We should include that information in the quiet hours gui element thing." Passed to the rung 3 agent the same hour.


## 2026-11-01

**Decision:** Pipes, cables and similar runs to be laid along splines that snap to surfaces, within real "to code" limits, presented as augmented reality (the HUD layer); a full plan is being written (docs/design/spline-routing.md) before any build.

**Why:** Operator, verbatim: "We want to make the process of laying pipes, cables, and whatever else as easy as possible. I like the idea of using splines for things with certain \"to code\" things. Like right now all our cables and pipes are just straight tubes and 90 degree corners. With splines we could have curves. I figure this simplified version of interacting with machines, pipes, cables, etc. would be a lot easier for people to digest. We could say it's augmented reality. What we design could literally be used to AR whenever I can afford AR glasses. This is how we can justify the constellation lines we added to the skybox and real star catalog. I guess we would say it's all part of the HUD." Prompted by a post showing a spline mesh deformer with surface snap.


## 2026-11-01

**Decision:** Spline routing direction, part 2: real-world behaviour first, any run's material changeable, free placement (no grid or voxel cage), runs that function (length, material and route feed the simulation), features slid along a run (sprinkler, tap, drip emitter, tee, valve, junction), anchors including vehicle cable ramps, and tapping into infrastructure as gameplay (hacking an alien craft's data cables, opening a powered door's emergency release panel). Passed to the spline plan agent.

**Why:** Operator, verbatim: "We should go with what people would experience in the real world. I guess that means we should add a way of changing the material of the pipe/cable/tube/whatever. The spline/line/edge/vertex whatever should be easy to move. I don't want to suffer from fixed voxel placements. I want to see curvy cables/hoses and rigid pipes that area actually doing things instead of just cosmetic. It'd be cool to some how justify a player tapping into infrastructure elements to do things. Like boarding an alien craft, locating their data cables, and then trying to hack in. Like if there's a door and it has emergency panels to remove to manually open powered doors. Players should be able to open that panel. We also want to make adding 'features' to pipes/cables/hoses. Like we have a vertex along the spline we can move to add a water sprinkler for fires or watering plants or whatever." And: "The we could add the ability to add anchors or remove anchors to keep cables/hoses/whatever anchored with like those ramps so they can be driven over safely with heavy machinery/vehicals."


## 2026-11-01

**Decision:** Spline routing plan merged (docs/design/spline-routing.md, 23 rungs) with two dated findings (pipe and cable routing rules; manual door releases); PRIORITIES item 15, queued after crate split rung 1.

**Why:** The operator's two messages of 2026-11-01 (quoted in the design's section 1). Planned whole before building (CLAUDE.md). Three questions for him in section 19 (AR layer as a worn visor, copper-only drinking water, door failure direction), each with a recommendation. Research note: the eCFR web pages captcha scripted fetches, but the eCFR API (https://www.ecfr.gov/api/versioner/v1/full/<date>/title-N.xml?part=..&section=..) serves the same text; Public.Resource.Org hosts the IEEE 45.8 and IEC 60092-352 editions 46 CFR incorporates; the NEC and the 2024 IPC/UPC could not be read.


## 2026-11-01

**Decision:** Notifications rung 3 merged (3edb4d00e): task, call and game-event notices, the always-allow list, a sound per kind; BUG-221 (the raw task_* handlers checked no role) fixed.

**Why:** Operator 2026-10-30 "let's get it made"; the call rule is his 2026-11-01 decision (calls wait through quiet hours unless the person is on the always-allow list). The agent chose that the list also lets the listed people's DMs and contact requests through ("always allow" names a person). BUG-221 changes who may write the board: only moderators and admins create, edit or move tasks, verified members and up comment (matching the typed handlers' rules). Game events are local only. The warnings agent found BUG-221 independently; it is merging main into its branch to resolve the overlap.


## 2026-11-01

**Decision:** Rust warnings to zero merged and pushed (dde580edd, squash of the warnings agent; d88adcd76 journal with it): native and relay 0, held by scripts/warnings-ratchet.js in just verify and CI. CI green on the full SHA, the relay count 0 on Linux.

**Why:** Operator 2026-10-31 "Sounds like we have a reasonable path forward" (PRIORITIES 14). Verified on main first: ratchets 0/0, lib tests 5,364 (run again by hand after the first run froze beside helldivers2.exe, BUG-222), verify-relay 3,155, lints, rig-tests, doc links, release build, verify-runtime 3/3 with no game running. Its worktree target freed (20 GB).


## 2026-11-01

**Decision:** BUG-222: the full lib tests froze silently for two hours beside the operator's GPU game. Fixed in this session at his request ("Do this task here"), 387b7dd88: src/test_gpu.rs may_use() asked by every test that opens a GPU device, lib-tests.js names the tests that stood down and records the pass without them (the next run on the tree, game closed, runs just those), a 15-minute silence stops a run naming the tests in flight, tests/gpu_test_gate_lint.rs.

**Why:** libtest joins a finished test thread before printing its result and prints its 60 s warnings from the same loop, so a thread that cannot exit silences everything (read in the 1.99.1 source, reproduced with tiny_suite.rs hangs_silently_when_asked). The stop was at renderer::scene_target's device tests; the driver as the cause is inferred, not dumped.


## 2026-11-01

**Decision:** Crate split rung 1 dispatched (general-purpose agent, its own worktree, brief in the scratchpad orch-split1-brief.txt): test-support feature for the core's test helpers, one way to name the repo root, then the workspace with humanity-core and humanity-protocol, every source-walking tool updated with each lint proven red on a moved file, CLAUDE.md Architecture rewritten, build times measured.

**Why:** PRIORITIES 10's next rung, waiting only on the warnings merge (both touch most files). It needs main merged before its final gates: src/test_gpu.rs joins the core's test helpers, and scripts/lib-tests.js changes under it.


## 2026-11-02

**Decision:** Crate split rung 1 merged (91d131282, squash of the agent's 12 commits): the Cargo workspace, crates/humanity-core and crates/humanity-protocol, test helpers behind a test-support feature, the repo root only as env!("HUMANITY_REPO_ROOT") (tests/repo_root_lint.rs), every source-walking tool reading crates/. The build slot reinstalled from the main checkout (it names the new crates).

**Why:** PRIORITIES 10's rung 1. The staged tree was byte-identical to the tree the agent's gates passed on (lib tests 5,586 names, the same set as main, 5,366 passed; relay battery 3,201, same set; verify-runtime 3/3; release builds both). Rechecked on main by the orchestrator: both warnings ratchets 0, lints, the lib-test list. Four lints and the old ratchet had been blind to crates/ until planted violations showed it. Build times unchanged as planned (engine ~96% of lines); the gains start at rung 2.


## 2026-11-02

**Decision:** CLAUDE.md's relay line corrected: the server build needs no GPU, but wgpu still compiles into it through the ungated renderer module until the split moves that out (it said 'no GPU deps').

**Why:** The split agent found wgpu = "24" non-optional in Cargo.toml on main before the split; `pub mod renderer;` is ungated in src/lib.rs, so making it optional is the split's rung 3 work, not a quick fix.


## 2026-11-02

**Decision:** Order: the spline routing's rung 0 (rules and materials as data, PRIORITIES 15) next, then crate split rung 2 (ship, terrain, systems), not in parallel.

**Why:** Rung 0 edits the cable registry (now crates/humanity-core/src/utilities.rs) and the ship's catalogs, which split rung 2 moves; and rung 2 is measured, which needs a quiet machine. Brief in the scratchpad orch-spline0-brief.txt.


## 2026-11-02

**Decision:** Morning: the spline rung 0 agent (stopped by the overnight shutdown with ~800 lines uncommitted in its worktree) resumed and told to commit first. Crate split rung 2 (ship, terrain, systems) dispatched in parallel with it, brief in the scratchpad orch-split2-brief.txt; it merges main once rung 0 lands and moves rung 0's new ship files with the rest.

**Why:** The operator, 2026-11-02: "I won't be playing any games. Just watching YouTube. So you'll have the PC essentially free for testing." That frees the measured rung now instead of after rung 0; the agent checks build-slot-status before each timing pair.


## 2026-11-02

**Decision:** Spline routing rung 0 merged (f6bd1c719, squash): run_rules.ron 101 rules in 14 kinds and 3 profiles, fittings/anchors/benders, pipe_materials.ron as the one material catalog with conduits.ron merged in (loader in humanity_core::run_materials), 279 rows each citing a finding or Ours; scripts/check-run-sources.js in lints and CI. A refutation pass over its numbers dispatched (brief orch-runrules-refute-brief.txt; data/piping and the findings document only).

**Why:** The staged tree equalled the agent's verified tree. Rechecked on main: both ratchets 0, validate-data 238, the source check seen red on a planted R45 and green restored. Refutation before rung 8 puts the rules on screen: the teaching-data rule (48 of 60 species records refuted in 2026). Rung 1 waits for crate split rung 2, since both move ship code.


## 2026-11-02

**Decision:** Run rules refutation pass merged (97caed5b7): 84 of 101 rules confirmed, 6 corrected, 2 refuted; 16 of 67 sizes corrected; findings R45-R53 added. The 2014 NEC is readable (Public.Resource.Org on archive.org) and is law in manufactured homes through 24 CFR 3280, so NM cable bends at least 5x diameter (the maker's ~4x is tighter than code) and several Ours rows became Law. Follow-up: routing_rules.ron no longer cites NEC 300.4 for power above water (refuted: 300.4 is physical damage); the design's new section 7.4 records eight decisions the data cannot settle, each assigned to a rung (inside vs centreline radius on BendMin first, rungs 3 and 8).

**Why:** The teaching-data rule: refute before a rule reaches a screen. Checked on main: check-run-sources 286 rows (R53, D19), validate-data 238, doc links 0. Numbers only from the NEC (NFPA copyright).


## 2026-11-02

**Decision:** Operator answers recorded (his words in the designs): the spline plan's three questions all as recommended (the AR wearer is a category of gear, visor, glasses, contacts or implant, and the layer starts simply on; copper-only drinking water as the ship's rule; doors fail per type with releases on both sides); the bottom strip's 1-5 (a mute for this session / one day / one week plus a Library document; the title keeps the bar; a lawyer when there is money; chat footer desktop only; the Humanity page IS the overview, after a plan for the top menu, Play and Characters, and the Characters page evened out); tasks: own tasks private, shared only between the person's own devices, never readable by a server, the server board as BUG-221 left it ('the safest option'). Dispatched: the warning-bar mute + Library document, and the Characters page relayout + the top-menu plan. Queued: the tasks plan and BUG-217's fix, after split rung 2.

**Why:** Usage 61% with 3 days 5 hours left: two new agents beside split rung 2, not three. Bottom-strip questions 6 and 7 (the website front door, the demo character) and the landing page stay open.


## 2026-11-02

**Decision:** More operator direction: the tasks plan approved ("I like this. Let's do it.": Mine, Shared with people I choose, a server's board; Mine first) and dispatched with BUG-217; the website front door: "Start here" with a search liked, plus a title-screen top with buttons to in-depth areas, a row of #announcements update cards (1 to 9 columns, he cannot judge how many fit his monitor or phone) and a read-only slice of #general (5 to 9 lines); a design + prototype agent dispatched with screenshots at 2000x1125, laptop and phone, and the #general slice treated as a privacy question (posters' consent, an admin's choice of channel, a moderation delay). Worlds/saves/homes and Servers (joined + a browser) pages: "Thoughts?": passed to the Characters plan agent as options.

**Why:** His words are quoted in the briefs (scratchpad orch-tasks-brief.txt, orch-frontdoor-brief.txt). Five agents in flight at 61%+ weekly: the front door agent writes no Rust, the tasks agent plans before it compiles.


## 2026-11-02

**Decision:** Front door design and prototype merged (159636251; docs/design/front-door.md, web/prototypes/front-door/, never served). BUG-223 fixed (06ce44527): the chat wizard said messages are encrypted; channel posts are public to anyone (GET /api/messages checks no key). Open for the operator: members-only channel reading by default, robots.txt for /api/, and the front door's own decisions (adopt it, column width, the chat slice and its consent rules, the seven Start-here answers, the cold-reader test only he can run).

**Why:** A false privacy promise to every new person is work now (the 2026-10-09 rule). The other session's web chat store fix (claude/zealous-raman-7aba0c) now becomes BUG-224 when it merges, BUG-223 being taken.


## 2026-11-02

**Decision:** Warning-bar mute merged (d695b1a31): this session / one day / one week, ending at its time, at the next launch for a session, on a new version; the title and the warning's own Library page always show it; Settings > Notifications > Muted; docs/user/rights/unfinished_software.md grown into the in-depth page. Two hollow checks fixed first (5018f9c08): run_materials' misspelt-field test (failing on main since 97caed5b7, its anchor text gone) and the em-dash lint, which saw only src/gui literals and now scans data/i18n too.

**Why:** Lesson: validate-data selects tests by NAME, so a data change's check on main is not its tests: after a data merge, run the tests of the crate that loads it (lib-tests --crate) too. Overrulable calls the agent made: no second Library page (the bar's existing page grew), the website's session mute is per tab, the row lives under Notifications.


## 2026-11-02

**Decision:** Front door: no chat on the front page ("That's fair. We can just exclude the chat on front page."); a signed release's update card gets its own dressing (his request: "when I sign its widget dressing is slightly different from the normal update ones"); the front door agent resumed for both plus screenshots at 2560x1440. His display is a 65-inch TV at 2560x1440, 120 fps (memory MEMORY.md Machine); the Characters agent told to size for it.

**Why:** His screenshots arrive downscaled to 2000x1125, so layouts measured on them were 0.78 of real. The signed-card idea is his own; nothing elsewhere may tell him a release needs signing.


## 2026-11-02

**Decision:** Characters relayout + top-menu plan finished (branch worktree-agent-a07b48f503974bc0d, the top-menu plan (top-menu-and-game-pages.md, on the Characters branch until it merges)): columns as shares (WHO a fifth, WHERE 0.44), cards for homes and servers, the character centred in the stage by a camera lens shift, 141 words moved to keys; plan recommends A1 (menu by Real/Sim, Inventory/Crafting/Quests into the game), B1 (an Overview section first on Humanity), C1 (keep Play and Characters, Play says what it repeats), D1 (Worlds and Servers pages, Servers first). Tasks finished too, back for the unreadable-file fix. Both merge AFTER crate split rung 2 (lib.rs, camera, engine files). BUG-225 logged: Settings Font Size does nothing, which matters on his 65-inch TV.

**Why:** Rung 2 has been in final gates for hours; landing two Rust branches first would make it re-run them. The Characters agent closed the operator's own game gracefully to take GPU snapshots (allowed, 2026-10-13).


## 2026-11-02

**Decision:** NAVIGATION DIRECTION (his words): "The more we develop the more I think the going to a single top menu might've been a mistake. Previously we had a double top menu. Like the "primary top menu bar" is parent categories. Still pages in of themselves but, by going to that top page or hovering over that top menu button would popup the secondary top menu." Four parts per page: primary top menu, secondary top menu, page content, collapsible footer featuring chat. Page content modes: single column, left/right, left/middle/right. Layers: primary 10 (on top of everything), secondary 20, the unfinished-software warning 21 ("we don't want the footer covering it"), footer 30, page content 40+.

**Why:** To be written into the top-menu plan (top-menu-and-game-pages.md, on the Characters branch until it merges) (Characters branch, merging after split rung 2) as the chosen direction replacing options A1-A3, then designed for both apps before building. Queued behind the front door build at the weekly pace (69% used, 3 days left).


## 2026-11-02

**Decision:** CHAT ACCESS (his words): "Nonaccounts should be available to view. Unverified users with a chosen name should get to type reply and share 1 URL at a time. Verified get to share files/pictures/whatever." "Yeah, we should have the ability to set channels to private/public." He asked what he is forgetting, and whether there is a non-account way to view chat ("I thought it redirects people to the pick a name page"). Robots: "Agreed" to members-only-capable channels plus robots.txt; asked what else robots.txt should do.

**Why:** A chat-access design (read and post levels per channel, per role) is queued after the front door; robots.txt, a sitemap and an X-Robots-Tag noindex on /api/ go into the front door build. AI training crawlers: his decision, open.


## 2026-11-02

**Decision:** Front door ADOPTED ("Let's do it."), standard column; no chat on the web front page ("It's not worth the hassle... The app has the footer chat"); the signed mark kept and added to Devlog ("Keep and update devlog too."); the release-signature route decided by the orchestrator: the updater's verify half moves to a relay-linkable crate (humanity-protocol likely). His screen: 100% scaling, about 4 feet away at a sit/stand desk; phone OnePlus 9 Pro (about 412x915 CSS). Build brief: scratchpad orch-frontdoor-build-brief.txt.

**Why:** At 4 feet the 100% page's text is about 2.5 times larger to his eye than at the 10-foot TV guideline, so 100% is fine for him; BUG-225 (Font Size does nothing) still gets fixed. The Devlog's per-visitor GitHub API calls leak visitors' addresses: it reads our endpoint instead.


## 2026-11-02

**Decision:** Merged and pushed: crate split rung 2 (63abd9039, CI green, the relay built on GitHub in 5 min 19 s), the Characters relayout + top-menu plan (c6905e97e), tasks rung 1 Mine / BUG-217 (4ef35d96d). The combined tree rechecked on main: warnings 0 native and relay, lints, rig-tests 1,437, the full lib tests 5,414 passed.

**Why:** Rung 2 first so the two Rust branches resolved its path renames once each on their own side. Next: the front door build (in flight), then chat access, then the double-top-menu design, then BUG-225, then spline rung 1; one agent at a time at the weekly pace.


## 2026-11-02

**Decision:** Front door built, merged (505573012) and LIVE: united-humanity.us opens on it; /api/front-door and /api/releases serve the cards; robots.txt, sitemap.xml and X-Robots-Tag noindex on /api/ live. The release verification moved to humanity-protocol (logic unchanged, both halves; tests on the real v0.1547.0 and v0.1543.0 pairs). just send-release-signatures --backfill run against the live server: every signed release on GitHub accepted after the server checked it, so the cards show Signed. BUG-226 and BUG-227 (security: the old welcome step followed a javascript: ?return=) fixed. CLAUDE.md's Ed25519 roles line now counts the release signature. Chat access levels dispatched (brief orch-chataccess-brief.txt).

**Why:** Checked live in the browser pane: the Signed mark present, no console errors. The backfill sends only public files the server verifies itself, so it needed no secret. Open for the operator: AI training crawlers, the robots disallow list, noindex on /files/<id>, the Devlog losing inline notes.


## 2026-11-02

**Decision:** Operator's answers, late 2026-11-02. AI training crawlers ALLOWED ("Allow them."): robots.txt says so; robots-web test 2b fails if any crawler gets a group of its own (seen red with a planted GPTBot block). Chat access: all six additions approved ("All these make sense."); @everyone for moderators and admins only ("I feel like everyone should be reserved for mods and admins."); a badge for each level (Anyone, Members, Verified, Mods/admins); later, a mark by the names of people with things for sale or download ("no icon for someone that doesn't have an account"); verification today is him vouching for people he knows in person or through another platform, and he wants options. All of it was sent to the running chat access agent. The six questions (Who, What, When, Where, Why, How) become pages, shown as cards on the front door and the Humanity overview. Back and forward like a browser, the mouse's back button included. Full-screen popups: a dimmed, click-to-close backdrop over everything, the top menus included, then the window, then its controls. These three go to the double-menu design. BUG-228 logged: an AV1-in-MP4 chat video would not play; the screen showed the Matroska reader's own words; chat's Play here never tries the ffmpeg conversion that the in-world screens use. Full release notes on our own site: send them to the server at release time, signed, like the release signatures. The game's intro and setting, and why a person who comes back is still themselves: ideas given, and a setting design waits on his pick.

**Why:** His verbatim words are in this entry and in docs/PRIORITIES.md item 16. Cause of BUG-228 from his run.log: "no decoder for AV1 video ... (0xC00D5212)", then our own Matroska error. On verification: "It's technically a server for me and HumanityOS. I want to be able to backup our dev files and some of my personal files on there." So verification grants sharing within a storage allowance; it never claims his server's space.


## 2026-11-02

**Decision:** Chat access rung 1 merged. Per channel there is a read level (Anyone, Members, Verified) and a post level (Members, Verified, Mods). The relay enforces both on /api/messages, /api/pins, /api/reactions (members read through a signed POST) and on the socket. One link and no attachment below Verified; @everyone and @here for moderators and admins only. Only Anyone channels federate. Badges, the line above the box, Server Settings pickers in both apps, and the website's read-only /chat/read. BUG-229 (Server Settings Create and Delete did nothing) fixed. Added in the merge review: the visitor answer drops each line's signature as well as its key; the channel upgrade runs as ONE transaction; #announcements keeps its whole history public (anyone_since 0); two new upgrade tests; the seed script and storage doc fixed. BUG-230 logged (OPEN): an upgrade step that fails on a healthy file is treated as corruption by open_resilient.

**Why:** Signature: anyone holding a list of keys could match a signature back to its poster. The migration-guard review replayed both live schemas (safe) and found that a crash between steps could leave #general and #announcements at Members for good. #announcements: all 2,449 of its lines are the Deploy Bot's (checked read-only on the live database), and the front page shows them already. Gates seen red first: visitor signature, all-or-nothing, the v0.1456 database.


## 2026-11-02

**Decision:** Operator's answers, later still on 2026-11-02, and the work they started. (1) "We should add the pages... We can't leave anything out. Everything needs to be able to be done through the app.": a desktop Roadmap and Devlog page plus a parity audit of every one-sided page, folded into the double-menu design (dispatched, docs only). (2) Verification: a variety of routes; a donation counts ("verifies the person at least cares enough to fund development"), and proof from another account must be "elegant" and "easy" (recommended: one button shows a code, the server fetches the public page and finds it). Chat access rung 2. (3) The game's intro, his pick: arriving on a transport as a new crew member, check-in with a receptionist (bedroom, play style), general services for anyone never checked in, respawn at home or a chosen place; the link has a range that fleet upgrades extend. He asked how a final death out of range is enforced without bans: answered with a mind backup over the link (out of range you wake from the last backup, the trip forgotten), a recorder teammates can carry back, Hardcore as a per-character choice at check-in (a new crew member arrives; account and friends kept), Simplified costs only the pack. The setting design follows the double-menu design. (4) Channels: #general renamed #global, a #feedback channel (Anyone reads, Members post; `just feedback` for the orchestrator), #local as an ordinary row (reversing field test 4's merge). Dispatched after chat access landed. BUG-231 found and fixed on the way: the build slot's ledger tore under concurrent appends and one torn line held four lint compiles for the full hour.

**Why:** His verbatim words are in PRIORITIES item 16. Channels after chat access because the rename touches the same upgrade and the same files. public.guide follows releases, so until the next release its #general and our #global will not link: told him once. BUG-231: writeln! on an unbuffered File writes each piece separately; red with the old write planted (1,513 of 3,200 lines torn), green three runs.


## 2026-11-02

**Decision:** Navigation design merged (5aefdb02f, docs/design/navigation.md, design only): eight primary categories as pages (Humanity, Play, Chat, Home, Apps, Library, Dev, Settings), a secondary row each, every page placed once, the menu as one data file; one layer order (tooltips 1, urgent 2, popup controls 3, window 4, shade 5 over everything, primary 10, secondary 20, warning 21, footer 30, page 40+); the six questions (Who People, What Apps, When Roadmap, Where Servers, Why Mission, How How-to) as front-door cards; browser-like history (a step is anything with a web address; mouse side buttons, Alt+arrows; unbound in the world); the parity audit (Roadmap, Devlog, Rules, Worlds to build on the desktop; Mission on the web; People and Servers on both); eight rungs; twelve questions for the operator in section 16. CORRECTION to the previous entry's death answer: option 1 (wake from the backup taken when you left range, the trip forgotten) contradicts the continuity lore (one mind on two supports, never copied): a backup waking is the copy he asked about. The consistent version: out of range the mind needs a carried second support (a recorder); a death out there is sleep until the recorder returns to range, and you wake remembering everything; Hardcore ends a character whose recorder never comes home (new crew member on the next transport, account and friends kept); Simplified: the recorder always returns. Told him plainly. The setting and intro design agent was dispatched with the consistent version.

**Why:** The design came back with five mock-up snapshots (tests/snapshots/nav_double_*.png) and the staged tree equal to its tested tree; doc links, the words tests and encoding re-run on main. The correction: caught while writing the setting brief by re-reading the earlier continuity answer; a copy waking is exactly the teleporter worry in his own words.


## 2026-11-02

**Decision:** Game setting and intro design merged (docs/design/game-setting-and-intro.md, design only). Continuity held as three rules (never a gap, never two of you, never a copy: the link keeps nothing it could wake). Everyone is linked at BOARDING the transport, not at check-in (the orchestrator's note would have made a new arrival's first death final by accident). The recorder beyond the link; Simplified brings it home itself, Realistic needs a friend or the recovery run, Hardcore can lose it (the character ends; the person arrives on the next transport; home to a named heir or the fleet; never a ban). The arrival beat by beat (the ride hides the loading; the Arrivals desk maps simple/advanced onto the Cabin/Homestead starts; general services for anyone who walks past). Ten rungs; thirteen questions for him (the jump for small craft only; the fleet between the stars; beacons reach Earth; weapons are for things that are not people; 'the lifeline' as the player word, since 'link' means a URL in the app). Also fixed from its Appendix C: CLAUDE.md's Real/Sim toggle section (the toggle was removed 2026-07-16), the same stale toggle in docs/website/index.md, app-bottom-strip.md, engagement-modes.md and quest-chains.md, game-modes.md E ('nothing happens' on death), and FEATURES' live_save path after the crate split.

**Why:** Verified the toggle's removal in two-realities.md before touching CLAUDE.md. The design's other stale items (ship scale, raiders in the turret minigame, the respawner's 'reconstruction' wording, spawn.ron unread) wait on his answers or are design work of their own.


## 2026-11-03

**Decision:** Chat channels merged (1555bff85, docs/design/chat-channels.md): #general renamed #global everywhere, the live history moved inside the chat access upgrade's one transaction (row, levels, stamp, lines with their raw_json channel rewritten, threads, federated lines, reactions, pins; the search triggers remade); #feedback on every server (Anyone/Members, federated) from one compiled-in data file, data/server/default_channels.json, which replaced four hand-written seeds; `just feedback` reads it without a key; #local an ordinary row, a server's name folds its rooms (reversing field test 4). BUG-232 fixed with it: the Civilization page's most active channel asked for a column that does not exist, and now names only a channel anyone may read, since /api/civilization is public.

**Why:** Reviewed against the live database read-only: 149 lines in #general, every raw_json valid and naming it, no other table naming it; the default channels are made after the upgrade, so the history cannot be stranded. The agent did not run the two-relay federation test; the orchestrator did (3 passed), with the chat access, default channel and civilization tests (15). The regenerated app/web bundle was kept: it is generated from exactly this tree's web files. public.guide follows releases, so its #general and our #global will not link until the next release.


## 2026-11-03

**Decision:** BUG-225 merged (26a91047b): Font Size is the desktop app's zoom factor, 100% to 200%, set before every pass (gui/font_size.rs); Ctrl and +/-/0; the in-world screens keep their own scale; the web menu waits for navigation rung 5. The respawn and revival design merged (77665250a; BUG-233, castable fantasy spells, logged; its fix waits on his magic answer). Dispatched BUG-235 with a lint: the orchestrator's call is to REMOVE the 'Profile Visible to Others' switch now in both apps (it did nothing, so it lied), say plainly on the Privacy section what the tier's switches hide, and ask him whether to build a real one; plus a std-only lint that fails when a bound setting is read by nothing but its page and its save (Dark Mode, BUG-234, its one listed offender).

**Why:** The 2026-10-09 rule: a privacy finding is work now, and a control that does nothing is worse than none; removing a false promise is reversible, building the real one is his design choice. The lint closes the class that produced BUG-225, 234 and 235 (all saved, loaded and read by nothing).


## 2026-11-03

**Decision:** Merged and pushed, each reviewed against its tested tree: BUG-235 by removal plus settings_used_lint (c0ca48486; five more dead web switches removed; BUG-237/238/239 logged); BUG-228 AV1 in MP4 (d6404c53e; the dated MP4 finding first, mp4-atom =0.17.0 checked on crates.io: same publisher since 2024, 637k downloads; one open point for him: ISO's patent database for 14496-12/-14, readable only in a browser); the Files places in red, green, blue (e87c39fb1; two new green places, Yours on <server> and Your shared files); navigation rung 1, the menu as data with no visible change (5ac00d756; nav_bar_full.png byte for byte; the web copy generated into shell.js with a --check). Dispatched the privacy follow-ups BUG-237/238/239 as one agent. Pacing: 83% weekly with 2d14h left, so one agent at a time from here.

**Why:** Each squash was confirmed identical to the agent's tested tree before committing; removed test lines were checked for replacements (the Admin-place guard survived the Files reorder). The privacy follow-ups are 2026-10-09-rule work: a person must always be able to get back to private, and no screen may promise what the app does not do.


## 2026-11-03

**Decision:** Merged and live: the privacy follow-ups BUG-237/238/239 (44b3ea9db; Spotlight removed until its live-stream promotion is built; BUG-240 logged); a live fix the tests could not see (a5a1041db: the website's Privacy level cards showed their keys, because shell.js adds i18n.js after the page's own scripts; settings.html now loads the words first, test 7 holds the order); BUG-230 (0d4d1c978: the start checks the file read-only first, only that phase can call it damaged, the whole upgrade is one transaction with a commit hook, a failed upgrade stops with the step named and the file untouched; confirmed on united-humanity.us: 'Database opened', nothing quarantined, 2,595 messages). Dispatched BUG-240 with BUG-236 as one small batch.

**Why:** The live words bug was found only by looking at the deployed page in the browser: a vm harness that hands in i18n cannot see the page's script order (memory feedback_checks_that_cannot_fail updated). BUG-230 changes how both servers start, so the hook's removal on commit and drop and the pragmas outside the transaction were read before merging, and the live start log was read after the deploy.


## 2026-11-03

**Decision:** Operator, 09:15: "pause work so i can game". Everything stopped: the navigation rung 2 agent (stopped mid-work, its 42 changed files saved as one WIP commit on worktree-agent-accb98ed989339d27, unchecked, committed with --no-verify so the pre-commit compile would not load his PC while he plays). No cargo, rustc or game process left running. BUG-241 live: the public directory on united-humanity.us is empty until people choose.

**Why:** Resume rung 2 from that WIP commit (SendMessage the agent or brief a fresh one with orch-navr2-brief.txt plus the branch) once he says to carry on; run its gates then, since nothing on the branch was verified.


## 2026-11-03

**Decision:** Afternoon merges, each reviewed against its tested tree: navigation rung 2, the double menu on the desktop (e3b00d009; Life as the working name; Play tap opens its page, an 800 ms hold enters the world; More; pages waiting for rung 7 not drawn); BUG-242 the sidebar s one room row for every server plus the DM preview levels (85cd9778c; BUG-243 logged for the scratchpad and voice-roster rows); links to chat channels in both apps (f2165d2f6; /chat#x for signed-in and visitors, Copy link, #global the default everywhere, /api/server-info no longer lists members-only channel ids to anyone). Dispatched the per-person profile controls. His other answers today: #global history is there (101 of 149 lines his); his v0.1547 desktop reads unsigned so it sees nothing (the release fixes it); visitors see only posts since #global opened, to keep the promise made to the 15 other posters (BUG-223); offered a per-author opt-in for his own old posts. Commons: public.guide s room is id general shown as global; both join at its next release.

**Why:** Usage 91% with 2d5h left: after the per-person controls, hold new work until the reset unless he asks. A release would fix four things he saw today (the empty #global, Commons, the directory out of step, and everything since v0.1547).


## 2026-11-03

**Decision:** v0.1548.0 released (the operator: "Alright, let's do a release."): the batch since v0.1547.0 (155 commits). Checks on the release exe: lints, rig-tests 1,497, lib tests 5,535, verify-runtime 3/3 with 0 panics, verify-screens 13/13. Tagged at ae5ce4cc4, published Latest, delivered (HumanityOS.exe holds this tree). public.guide follows releases, so its #general becomes #global and #feedback is made there at its next follow, after which Commons pairs them.

**Why:** His release brings the desktop in step with the server (signed history reads, the directory word) and fixes the empty #global in his app.


## 2026-11-04

**Decision:** The operator: "Let's work on what we can until usage runs out." Merged since the release: navigation rung 4, Back and Forward like a browser on the desktop with the mouse side buttons (5662c257c; src/gui/history.rs go/go_to, page_change_lint; unbound in the world), and rung 3, one layer order in both apps (8776dc8dd; src/gui/layers.rs; the shade over everything; the urgent band; every popup closes one way; the website's --z-* scale with 123 literals moved and 17 shades now over the menu). Dispatched the last small batch: BUG-243 (sidebar rows) and the invite links that hardcode united-humanity.us (BUG-245).

**Why:** His direct asks first (the mouse back button, the popup shade), then the small fixes, while about 4% of the week was left.


## 2026-11-04

**Decision:** Small wins, the operator: "Let's work on small but big wins." Merged: BUG-243 (every sidebar row a line of text tall) and BUG-245 (invite links name the server's own chat), 9581907ce; the code map and crate cards regenerated, 4ddeaf287; the front page's search suggestions float over the page (his screenshot), 3dcf3eee3, checked live (0 px moved; a press outside closes them); BUG-246 the server row's right-click menu, BUG-247 the dead group scope removed, BUG-248 one XP curve for the website and the game, the abilities header, and BUG-249 a relay race behind the flaky federation test (the forward awaited: an outbox write and queue sends, no network wait), d9b2942e4. GitHub Pages timed out on GitHub's side once and was rerun.

**Why:** 97% of the week used at the end: STOP new work until the reset (2026-11-05 ~19:00 Pacific).


## 2026-11-04

**Decision:** v0.1549.0 released (the operator asked for a release of the fixes since v0.1548.0): Back and Forward, Escape back to the opener, one layer order, the menu hints under both rows, the sidebar rows, the right-click menu, invite links, BUG-249 and the rest. Checks on the release exe: lints, rig-tests 1,505 (after updating apps-web test 10 for the website Download tab, which the Download change had broken and which only the full battery caught), lib tests 5,557, verify-runtime 3/3 with 0 panics, verify-screens 13/13. Tagged at 2edc3fae7, Latest, delivered.

**Why:** His request; the release brings his desktop the week's navigation and chat fixes.


## 2026-11-06

**Decision:** BUG-252 lasting fix merged (e2e9de789): servers install the release's own copies of every file they run from outside the checkout (scripts/server-files.txt + install-server-files.sh, called by the deploy, just sync and relay-follow), brief's SCRIPTS row compares md5s, the watchdog's recovered notice goes to admins only, and build leftovers are cleared every deploy. Verified live: united-humanity.us disk 70% -> 45%, target/ 29 GB -> 38 MB, relay not restarted, healthy. public.guide puts its stale backup script right within ~2 h of the next release.


## 2026-11-06

**Decision:** Social accounts direction (operator: 'I'm liking the idea. Can we do a unified inbox too? Or like receiving full replies/DMs?'): an Outbox (post once to the HumanityOS profile, channels and connected social accounts) and a unified Inbox (replies, mentions, DMs beside HumanityOS's own), one feature for everyone. Lines agreed in the proposal: AI-drafted posts labeled as AI, a person taps Post (safe by default), the person owns accounts and keys, keys and fetched messages on the person's device in the vault and never on our relay (removed DM tables stay removed), groups share an Outbox with roles and the key sealed to approvers' key cards, our own site first with copies linking back, platforms as data. HumanityOS's own accounts are the first user (Claude drafts, the operator posts). Research + design agent dispatched: a dated findings doc on the social platforms' APIs, then the outbox-and-inbox design doc (both in progress in a worktree). Open for him: which platforms first, the account name, a new account vs @Shaostoul.


## 2026-11-06

**Decision:** Wave merged to main (each reviewed, staged tree = tested tree, CI green): BUG-250/251 7117dbd1e (main file removable; a kept item's keep ends when a file added after it is promoted, the orchestrator's review catch); security 78072c92c (str0m 0.25, kira 0.12, our own Web Push RFC 8291/8292 on p256 0.14, rsa removed, cargo audit clean; live: relay restarted, VAPID key loaded unchanged); inline chat videos 600a55ad0 (nothing fetched until Play, one at a time, off-screen frees the decoder); social finding + design 4fa21fafb (13 platforms, Mastodon and Bluesky fit; 14 open questions recommended); BUG-253/254 f6631f02b (world held until Enter with no time lost; pies' numbers beside their own names). Follow-ups dispatched: web push endpoint SSRF + fetch_link_preview's same hole (shared private-address guard), chat video poster frames made at upload. A critic over the batch's seams and a full test-lib on main are running. Desktop changes wait for the next release (his go-ahead).


## 2026-11-06

**Decision:** Operator decisions this evening: (1) unstrippable pictures: 'can we have an option to send or refuse?' -> refused by default, the app asks, 'Send anyway' is a signed flag (privacy-fix agent). (2) No posting from the project's accounts until more security work is done ('Let's get more of the security stuff finished before you start posting.'). Replies only with his tap: 'Agreed.' EU desk: 'We'll wait until later'. X: he won't pay for now; the project's X account uses copy-and-open; automatic X posting only with a person's own X developer app. Bio line accepted ('I think that's fair'). One handle across platforms still to choose (check running). Badge-word test as a shareable Library page; the privacy post goes in the Library (new 'Your Privacy' category, About HumanityOS) AFTER the DM mailbox fix. (3) Video volume: remember-last on/off and a set start volume (e.g. 5%), and loudness normalisation by category (agent running). (4) Chat video dock: playing videos scrolled away go to an anchored dock with Minimize and Close; 'Let's have it follow around app. Like how we have the chat footer on nonchat pages.' (brief wk-pip.txt, starts after the seams agent lands). (5) In-world screens: aim assist with a line to the widget, resizable screens with edge handles and a cog for per-screen rules (agent running). (6) Music: a generative score at A=432 (a Tuning setting, 432 default), solfeggio tones optional and off by default with an honest no-health-claim label, plus a brown-noise ship hum tuned to the music's key and louder near the engines (research + design + 90 s prototype agent running). (7) 'we should do a wipe of the entire homestead and start fresh': audit of today's world + one mothership master plan + wipe/rebuild plan first (agent running); the wipe itself after he reads the plan.


## 2026-11-06

**Decision:** Operator decisions, night: MUSIC: add deep drums and steel drums; 'Let's just keep focusing of 432 Hz.'; 'let's build up our free library'; downloads approved 'Let's go all in' (FreePats upright piano, VCSL, VSCO 2 CE, Karoryfer guitars; raw to E:\HumanityOS\instruments-src, never git) with Settings > Music > Instruments like the star catalog tiers; no AI music; styles as data ('Loving this idea'), plus high-octane danger moods (meteor storm, invasion). SOUND: per-sound levels editable in Settings ('Can we edit them in the settings menu?'). SCREENS: a page on a wall screen lays out for that display's size/aspect and a Full window / 3D / picture there fills that wall screen; one chat video at a time across app + wall screens ('Agreed'); a CONTROL ROOM with one fixed screen per app page. MOTHERSHIP: plain cylinder drum decided; homesteads one per plot on the drum floor (multi-storey homes OK, never stacked homesteads), apartments may be multi-storey around an atrium with trees; Commons: keep the exhibit room, retire the room block ('Let's try it'); no wild nodes aboard, ore from distant asteroids by drones, optional piloted drone mining with fuel and cargo limits; districts removed, realism the standard; Neighbourhood 1 'Ideally both' (homesteads + cabins); crew health maximised (noise rule from a dated WHO finding); ship size measured bottom-up by a space program; the garden goal 'a minimalist survival garden that provides all the nutrients it possibly can'. He asked whether 0.05 g cruise means 5% gravity aboard: answered no (1 g from spin on the drum floor, down leaning ~2.9 deg toward the stern while burning, 0.05 g in the spine). Agents dispatched: music engine rungs 1-3 (+drums, steel pan, styles, danger), instrument library, sound level editor, mothership plan decisions + space program + noise finding + drone mining design, survival garden (homestead-engineer), chat video dock (+one-at-a-time across screens), screens (+full-display pages, control room).


## 2026-11-07

**Decision:** Privacy branch merged (c6bed1e0b) after the migration review fixes; orchestrator changed two channel tests at merge to use temp folders, not the repo data/uploads. Privacy post lands in the Library now (relay + website half live 2026-11-07); its Fixed-on line must say the desktop half comes with the next update. privacy_by_architecture.md joins Your Privacy only with its opening court-order story sourced in a dated finding, or cut.

**Why:** Operator: Library page once the DM fix lands ("we are waiting until after"); CLAUDE.md legal findings rule: never keep an unsourced figure.


## 2026-11-07

**Decision:** Operator answers, 2026-11-07. PRIVACY: own-copy delay 20 s to 2 min "Sounds good."; old-numbered mailbox rows: "Just drop them now. Let's not bother with backwards compatibility until v1.0. At least not until people are regularly using the chat."; strip GIF comment blocks "Let's do that."; Files/Media/Shared Files ask Send anyway like chat "Let's do that."; ending pairing for good (own copies off the server with sync that works asleep, AND dummy traffic): "I imagine we want both." SHIP: "Let's start with a sector for 500 people" (asked to research the ~500 upper-limit claim); population targets "Let's aim for 1 billion and 10 billion."; burn vs coast: "some sort of mechanic that requires no thrusting. Like a teleportation tech"; asked how drum subsections could adjust to one or two axes for the thrust lean without gyroscope structure; farms "start with one but, allow for two or more"; asked if cradle = revive (it is a parking berth for a private craft; consider a plainer word); drones "not jump between stars but, at least jump to discovered nearby asteroids/comets"; garden wipe confirmed. GARDEN: new homesteader starts with "The comfortable one" (his direct answer, over the bare four-crop recommendation); food caps yes; mushroom room "Might as well include it. We need to eventually." (model the growing medium); crop data fixes yes; B12 tablet + fish option, vitamin D both, higher of male/female targets, 12 h sunline accepted ("Happy with all your suggestions"); asked how phosphorus is recovered. SCREENS: corners keep shape, 3 degree cone, cog in build mode only, control room = console room re-laid: "Sounds good." INSTRUMENTS: steel pan v1, FreePats Hang, Big Rusty Drums downloads approved: "Let's do it."

**Why:** Recorded verbatim at once so a compaction cannot lose them.


## 2026-11-07

**Decision:** Audio seams fix merged (13b1ed4d0). Notice chimes (notification, chat_message, success) moved to a new notifications bus with its own volume; sfx.error stays on ui (it answers the person own action). Hum hint corrected rather than making the hum follow Music Volume, because the hum is ambience and must survive the music being off. Website gets no Notifications slider: it has no per-bus volume control at all.

**Why:** Critic over the 2026-11-07 audio merges found Play and the game on different buses, an Instruments page claiming parts the music never played, the reuse switch ignored, no ducking, and a half-second world-entry stall; all confirmed by the fixing agent with red tests.


## 2026-11-07

**Decision:** Browser-to-desktop WebRTC interop proven after str0m 0.25 (ab6f857dc): DTLS 1.2 ECDHE-ECDSA-AES128-GCM, SRTP AEAD_AES_256_GCM, calls and files both ways against Chromium 157, through the relay forwarder. Kept as a permanent ignored check (just verify-browser-webrtc), in the release skill when WebRTC or a dependency under it changed. cryptography.md corrected: rust-crypto backend still links AWS-LC (dimpl rcgen) for the DTLS certificate.

**Why:** The upgrade swapped the DTLS stack and every existing test was str0m against str0m; a browser caller is the real case. The check found BUG-274 on its first runs.


## 2026-11-07

**Decision:** OPERATOR ANSWERED the 22-question list (2026-11-07 afternoon): "All of this sounds good so far. If we have to change anything in the future we will." So every recommendation stands as DECIDED: (music) recorded calm parts kept, he will listen; build music.md rung 5 self-meter next instead of retuning moods; video ducks music 12 dB (no phrase pause); Escape keeps music+hum -6 dB even on Chat; installed mode must carry sounds.toml and the music data before v1; danger music 2.5x cost accepted; hum level stays until he listens at the end of First Street; electroswing after a CC0 brass set is found and approved; 78s only after a dated legal finding. (calls) AWS-LC via dimpl rcgen accepted as documented + ask str0m/dimpl upstream for a non-rcgen certificate path. (unpairable DMs) sent log hourly + on close; cover traffic ON by default with a cost-stating switch and a per-server admin rate; non-PQ blind tokens accepted for now, PQ version later. (ship) Drum 1 built as short drums turning in pairs; the whole fleet jumps between stars, small craft and drones make short jumps from it (reverses 2026-11-03 motherships-never-jump); fleet ~204 ships for 1 billion / 2,033 for 10 billion accepted; place the minimal four-crop garden block now, comfortable garden once hydroponic yields exist; drone jump reach 3 AU, costlier as the hold fills; home wipe keeps the homestead design and upper floor as the template without the train platform and teleporters; his character and save kept, the car moved home. (dock) as built: world entry pauses it, under page windows, a tab on crowded pages, may cover Library text. Analytics: none, agreed. Social: for now he posts by hand to his own Shaostoul accounts to test the Outbox copy feature; the new project account (JoinHumanityOS recommended) comes soon.

**Why:** Answers mark these design docs open questions as decided: the next agent in each area (music self-meter, unpairable DMs rung A1, mothership rebuild, garden block, drone mining) must mark them decided in its doc (music.md, unpairable-dms.md, mothership-master-plan.md, survival-garden.md, media-player.md) and must NOT re-ask.


## 2026-11-08

**Decision:** Operator answers on the AI scan and the animation plan. SimReady assets: GO ("Stuff we don't have to make saves us time"), integrate once the legal finding lands. Audio8 TTS: acceptable as a start until something universal, with the new CLAUDE.md rule that hardware-gated features say plainly what they need (828818889). Animation: rungs 0-2 now (agent running, wk-anim1.txt, rungs 0-1 first, body-agnostic, downloads listed for his approval); NVIDIA weights only as an optional upgrade pack like the star catalogue; community CC0 mocap yes; own body in first person by default with a Settings switch and Reduce motion; default mode by budget; new crate humanity-animation. OPEN: which body (he asked for pros/cons; MakeHuman CC0 recommended), which motion data (recommended Quaternius for rung 1, 100STYLE + CMU + ACCAD for motion matching).

**Why:** His replies of 2026-11-08 evening.


## 2026-11-08

**Decision:** v0.1551.0 released and delivered (privacy BUG-278..285; checks: lib 5773/0, rig-tests 1623/0, verify-runtime 3/3, fuji-forest 28.1 fps so the 18.6 earlier was load). Live: BUG-285 applied by itself on united-humanity.us (600/700, UMask 0077); public.guide chmod 600 by hand until its follower updates; api.github.com removed from the live nginx CSP (backup /root/humanity.nginx.bug281.bak). Operator answers: SimReady download approved (712 files, 2.45 GB to E:/HumanityOS/simready-src) and the home set ships in the app, "easy to access" (phase 2 running); splats excluded for now; health data is iterative, information never medical advice; new CLAUDE.md norm: compare alternatives for every new tool (20a66044a); body = MakeHuman with SOMA joint map; motion data plan accepted; volunteers page docs/outreach/volunteers-wanted.md. Running: animation rungs 0-1, SimReady phase 2, NPC brain+voice scan, food labels plan, whole-Earth maps plan (wk-earthmaps.txt), asset packs scan.

**Why:** Operator replies 2026-11-08 night.


## 2026-11-08

**Decision:** Ingredients and labels merged e8992c624 (finding 2026-11-08-food-data-sources.md + docs/design/ingredients-and-labels.md; rung 1 = allergen classes US/EU/Canada + a typed-label checker + avoid list; retire data/items/foods/ prototype). 7 operator questions open (Open Food Facts at rung 9 off by default; a Health reviewer volunteer role before serious lines show; union of allergen lists; interactions only as regulators publish; avoid list device-only; Library Ingredients section; pets later). NPC brain/voice scan committed 20001de48; findings agent running. Whole-Earth maps agent told the Silverdale shoreline history and to pick ONE source per layer.

**Why:** 2026-11-08 night.


## 2026-11-09

**Decision:** Character animation rungs 0-1 merged babe0ab22 (crate humanity-animation, skinned bodies for every person, third person walks the body, 12 vantages). Operator questions open: MakeHuman young-adult download (~33 MB, recommended yes), Quaternius Standard zip 15 MB for licence inspection only (CC0 vs QAL conflict), walk speed (realistic 1.4 m/s walk, ~4 m/s run; simplified keeps 5/9.5).


## 2026-11-09

**Decision:** Maps: answers in whole-earth-maps.md section 14 (privacy ask-first, monthly packs, Washington downloads). All Washington sources on E:\HumanityOS\maps-src\ (Geofabrik extract 366 MB md5-verified; 8 WorldCover tiles 470 MB; GEDTM30 window 112 source tiles 601 MB + index.json + fetch scripts). TRAP: GEDTM30 metadata SCALE 0.1 is wrong, values are metres (Rainier 4412.7). Added 9.7 whole planet for a server, rung 8 procedural buildings (straight skeleton, facade grammar, modular kit, regional styles) shared with ship-home interiors. Q1-3 (GEDTM30, Overture, GitHub hosting) explained, awaiting his confirmation. Rung 1 dispatched.


## 2026-11-09

**Decision:** Ingredients answers recorded in docs/design/ingredients-and-labels.md section 14: OFF ok; serious health lines SHIP by default under the unfinished-software bar (his call), source one tap away, marker until a health professional reads them, refutation pass still mandatory; interaction warnings ship with "talk to your pharmacist or doctor"; allergen union; avoid list device-only; Library; pets yes, dogs first (his Doberman is confirmed chicken-allergic: do not re-research that). NOVA group from the label added (FAO 2019), with BMJ 2024 and Hall 2019 evidence. Educational post: posts/2026-11-09-processed-vs-ultra-processed.md.


## 2026-11-09

**Decision:** AI is optional, never required (operator verbatim: "people that don't want local LLM AI don't have to install it. AI needs to be optional, not required."). In CLAUDE.md (Dual modes) and memory feedback_ai_optional.md: no model in the app, each a chosen download, every feature works without it, and the model RUNTIME is a separate download too (operator: "Agreed."). The one-runtime finding must design for that. Posts: docs/outreach/posts/2026-11-09-ai-optional.md.


## 2026-11-09

**Decision:** Operator yeses before bed: MakeHuman young-adult set ("at least a male and a female"; fetched, 100 files 33.2 MB, E:/HumanityOS/makehuman-src/a8bc2d54, blob-hash verified); Quaternius UAL Standard to inspect (fetched via the built-in browser, E:/HumanityOS/quaternius-src/ual-standard-2026-11-09; its own License.txt is CC0 1.0; 43 clips, 65-joint UE-mannequin rig, no turn-in-place; addendum in findings/2026-11-08-character-assets.md); maps GEDTM30 + Overture + GitHub release hosting all "Yes."; NPC starting set "Yes", plus a dedicated doc (agent writing docs/design/embeddable-ai.md + findings/2026-11-09-model-runtime.md). Character rung 2 can start from the MakeHuman sources and the UAL clips.


## 2026-11-09

**Decision:** Embeddable AI merged a502eb880: docs/design/embeddable-ai.md (the plan, starting set only, alternatives in their own section) + findings/2026-11-09-model-runtime.md (one separately downloaded engine humanity-ai.exe: llama.cpp + audio.cpp pocket-only + tract for ONNX, stdin/stdout no network, CPU+Vulkan only; model files are hostile input). 11 operator questions in the plan section 15, each with a recommendation (all yes except bring-your-own-model: not before v1.0; character memory off until tested).


## 2026-11-09

**Decision:** Asset source licence findings merged 0f74d9660 (findings/2026-11-09-*: poly-haven-and-ambientcg, gazebo-fuel-models, amazon-berkeley-objects, kenney-assets, sketchfab-cc-models, reference-3d-collections, open-3d-sources-index). Poly Haven + ambientCG CC0 first choice (Poly Haven electric_stove first); Fuel model by model; ABO CC BY 4.0 from Amazon bucket only, generic names; Kenney robots.txt bars ClaudeBot/Claude-User (rule added to wk-common.txt and memory: read robots.txt first); Sketchfab CC0/CC BY by the operator's own account, NoAI excluded. Operator questions per source in each finding (ABO wants an 83 MB metadata download approved).


## 2026-11-09

**Decision:** Released v0.1552.0 (d199e9183, tag + GitHub release, delivered: check-delivery OK). Checks: lints (file_size_ratchet caught src/gui/mod.rs 4,802 > 4,800 after two merges; fixed by shortening two module comments, exe rebuilt), 1,639 rig tests, 5,820 lib tests, verify-runtime 3/3. No WebRTC change. Second release allowed today if needed.


## 2026-11-09

**Decision:** Overnight loop merges: SimReady phase 2 afd53853d (40 models, Medical Bay pack uploaded to assets-simready-1 with --latest=false and verified by re-download, Furniture detail, BUG-286 Kenney furniture centred, home body build 1,070 to 502 ms; close-view GPU +0.78 to +0.97 ms over budget: a perf pass recommended, not done); maps rung 1 68079854d (shore_probe gate red where predicted; Norderney passed wet/shallow so a `dry` rule was added; map_tiles.rs; OSM credit on its own layer; maps agent's BUG-286 renumbered BUG-287); BUG-287 fixed da35a4876 (tier installed only when a tile file exists); a stray CR in BUGS.md made git store it as binary CRLF, repaired 679b6e08d (lesson: insert new lines at line start, never before a \n in a CRLF file).


## 2026-11-09

**Decision:** v0.1552.0 mirror: the Build Desktop run 42632124185 hung in scp "Upload binaries to VPS" twice (degraded server-to-GitHub/Azure path). Cancelled it; the server pulled the 14 assets from the GitHub release with curl -C - and a stall limit, all SHA-256 matched GitHub digests, folder moved into place, regen-releases-manifest run (manifest backup /root/releases-manifest.json.2026-11-09.bak). Public manifest newest v0.1552.0, 14 assets. BUG-288 filed with the proposed fix (a provisioned server-side pull with digests + job timeout-minutes). The run shows cancelled in Actions: expected.


## 2026-11-09

**Decision:** Maps rung 2 reported (branch worktree-agent-a2518300d0a6a8d56, head 46ecce337): Silverdale coast vantages green at depth 13 and the tile tier; HOSMPAK1 packs, our own builder (feature map-build), nested lattice, shore band in the one formula, regions/water_carve retired; a tile-border ridge bug in the Sound found and fixed; road beds and building pads deferred. Reviewed (removed tests belong to the retired HOSMREG2 parser; gates passed on its tree). HELD, NOT MERGED: it commits 83 MB of packs (repo pack 1.24 GiB), permanent in history; the agent flagged it as the operator's call. Recommendation given: merge with packs in git, no rebuild until rung 4 serves packs from release assets.


## 2026-11-09

**Decision:** Operator approved all six morning recommendations. Merged: maps rung 2 9a36522e7 (Silverdale packs committed, 83 MB); BUG-288 fix c62f96da1 (server-side humanity-mirror-release, workflow ssh step with 60 min job limit), installed by the deploy and verified live against v0.1552.0. ABO listings read: 7,960 3D models, furniture and decor only, no appliances (addendum in the ABO finding). Answers recorded in embeddable-ai.md 15, whole-earth-maps.md, character-animation.md, open-3d-sources-index.md. Running: character rung 1b (real MakeHuman body, UAL clips, walk speeds by mode). Next (boots, after it): maps road beds + building pads + depth 20 inside packs.


## 2026-11-09

**Decision:** Merged character rung 1b (89fbc2dd5): MakeHuman female/male bodies (56 joints, 15 morph targets, our own converter), 12 Quaternius UAL clips retargeted, body chooser + PlayerLook::body over the network, Settings > Gameplay > Walking pace (Simplified 5/9.5 default, Realistic 1.4/4 m/s, data/game.csv). Released v0.1553.0 (second release of the day) with maps rung 2 and the BUG-288 mirror. Dispatched maps road beds + building pads + depth 20 inside installed packs (wk-maps3.txt). Agent questions relayed to the operator: keep the 8.6 MB body files with all 15 targets (rec yes), real clothes and hair from MakeHuman after rung 2 (rec yes, a download needing permission), build/ancestry sliders on the character page (rec yes).


## 2026-11-09

**Decision:** Evening merges: embeddable AI rung 1 f0b3f9aa2 (protocol crate, engine with its own workspace and --fake, client in a job object, Settings > AI, Dev > AI, no_ai_in_app_lint; fixed at merge: the client tests spawned the toolchain cargo.exe directly, mixing rustc 1.88 and 1.99.1, E0514; builds.md records the rule); body sliders 112305263 (build/proportions/ancestry rows in the body file, height held, PlayerLook::shape, crew varied); maps 2b 490fd3891 (road beds and building pads, no pack format change; depth 20 within 100 m of the camera, +2 to +8% GPU, over the 5% line at three of five vantages, kept because beds need depth 19-20). BUG-288 follow-up d29459841: the first workflow mirror ran out of 50 min at about 1 MB/s per connection; --parallel 4 added; v0.1553.0 finished by hand and verified live. MakeHuman system asset pack fetched (280,737,770 bytes, CC0) for clothes and hair after foot IK. CLAUDE.md: space is not scarce for real assets. Dispatched character rung 2a (foot IK, crouch, jump, height in metres; wk-feet.txt).


## 2026-11-09

**Decision:** Granite 4.0 1B GGUF fetched (approved, verified against IBM hash, E:/HumanityOS/ai-src/granite-4.0-1b); dispatched embeddable AI rung 2 (wk-ai2.txt: llama.cpp engine behind a feature, catalog compiled in, downloads with hash check, Remove, staging folder for assets-ai-1 which the orchestrator uploads). Seawalls approved for maps rung 3.


## 2026-11-09

**Decision:** MakeHuman face and body detail targets fetched (approved: 1,095 files, 17,742,966 bytes, every git blob hash matched; E:/HumanityOS/makehuman-src/detail-targets-a8bc2d54). Next character work after foot IK: clothes and hair (system asset pack) plus face and body detail sliders, each face built once per look change.


## 2026-11-09

**Decision:** Embeddable AI rung 2 merged (33e28b1e1): llama.cpp on the processor through the engine's own C file (src/llama/shim.c) building the pinned llama-cpp-sys-2 0.1.161 source with VS Build Tools' CMake; catalog compiled in; Settings > AI downloads, resumes, checks, removes; Dev > AI streams Granite. assets-ai-1 uploaded (--latest=false): engine zip 13,771,737 bytes, Granite GGUF, licence, README, each hash re-checked before upload. Coordinator calls on the agent's three questions: keep the C file (no LLVM install; fewer moving parts, the compiler sets every layout); do not bundle the VC++ runtime in the engine zip (HumanityOS.exe already needs it; a missing one is explained on screen); the Vulkan SDK question waits for rung 7 and is asked then as a download. bump-version.js fixed at merge to leave own-versioned members (humanity-ai-protocol 1.0.0) alone in Cargo.lock.

**Why:** Operator 2026-11-09: AI optional, runtime a separate download ("Agreed."), Granite approved ("Yes."). The three questions are technical calls, which memory feedback_code_comments asks the AI to take the initiative on; none is a taste or direction decision.


## 2026-11-09

**Decision:** Character rung 2a merged (3e4e6e691): feet on decks, treads, ramps and map terrain with locking and stair footsteps, crouch (hold C) and jump, the stance over the network (clamped), Settings > Gameplay > Animation (Realistic default, Simplified pelvis-only), height in metres, the player body on a planet drawn where it stands, BUG-289. Planted feet 0.1 to 1.0 cm over the ground in the running game; 50 bodies cost +0.21 ms cpu.animation. The agent's three questions settled without the operator: crouch gets a Hold/Toggle choice (hold default) for people who cannot hold a key, built by the look agent; crawling under low things waits for rung 2b's anchors; the start-from-standing snap waits for rung 3 unless seen in play. Dispatched "the look" agent (wk-look.txt): per-person shaped mesh built once per look change (versioned, reuse switch), detail sliders, the look over the network clamped, MakeHuman clothes, shoes, hats and hair fitted to the shaped body, textured hair rendering, the crouch toggle. rig-tests showed 2 failures once under load, 1679/0 on the rerun (unidentified flake).

**Why:** Operator 2026-11-09: clothes and hair after foot placement ("Yeah, might as well include these."), the detail targets ("Yes."). The three questions are technical or accessibility calls with an obvious answer, none a taste decision.


## 2026-11-10

**Decision:** v0.1554.0 released (AI rungs 1 and 2 with Settings > AI downloads from assets-ai-1, body sliders, character rung 2a, maps 2b, the mirror fetching four files at once). verify-runtime PASS 3/3 panics 0 on the release exe; lints and rig-tests green; lib tests passed on the tree before the bump. The flaky rig test was the orchestrator's own: mirror-release's --max-minutes test expected one file name, which --parallel made nondeterministic (fixed 58efda09a).


## 2026-11-10

**Decision:** v0.1554.0's macOS and Linux builds failed (BUG-290: dev_ai.rs named the Windows-only ai::job); fixed abe528e5d and released v0.1554.1 for every platform (verify-runtime PASS 3/3). Verify gained a native-linux job (cargo check --features native on Linux every push), red on v0.1554.0's tree via a temporary branch (deleted), green on main. v0.1554.1 is the second release of Nov 10 Pacific: no more releases until Nov 11.

**Why:** The dev host compiles native only for Windows, so a Windows-only name passed every local gate; the release was the first non-Windows compile.


## 2026-11-10

**Decision:** v0.1554.1 built on every platform and mirrored by the --parallel 4 puller in its first real run: "RESULT: ok: published 14 files (5.3 GB; 14 fetched now) in 6m38s; manifest rebuilt" (v0.1553.0 timed out at 50 min on one connection). united-humanity.us/releases/manifest.json lists v0.1554.1 with 14 files. BUG-288 closed in practice.


## 2026-11-10

**Decision:** The look merged (d7c095b52): own meshes per near person built on workers (versioned, reuse switch), 248 detail sliders, the look over the network through one clamping reader (relay caps once per 10 s, viewers only), 46 MakeHuman garments (174 MB, CC0), textured cloth and card hair, Crouch Hold/Toggle. Its three questions settled by the coordinator: keep the default outfits per wearer kind; keep 1024 px garment textures, BC7 plus a slot pool next with 512 as a low-memory setting; ship all 46 garments (space rule). Next: the look textures follow-up (wk-looktex.txt: slot pool for the 10-15 ms upload hitches, BC7, the 512 setting). No release until Nov 11 Pacific (two on Nov 10 already), so the look reaches the operator with the next one.

**Why:** Operator 2026-11-09 asked for clothes and hair and the detail targets; 2026-10-30 on stutter: we want to avoid it.


## 2026-11-10

**Decision:** The look textures merged: BC7 at conversion by our own encoder (scan in docs/reference/research/2026-11-10-bc7-encoders), a texture slot pool allocated at world entry, an RGBA8 fallback with an on-screen notice, Settings > Graphics > Garment textures (Full 1024 / Low memory 512). Worst upload 14.5 to 0.42 ms, garment VRAM 306.6 to 90.6 MB. Its questions settled by the coordinator: keep our encoder; reserve the pools at world entry (90.7 MB at Full, shown in Settings); the source PNGs out of the download is queued as its own change (bundle copy, data archive and data manifest together, thumbnails kept).

**Why:** Stutter (operator 2026-10-30: we want to avoid it) and the 5% waste rule.


## 2026-11-10

**Decision:** Own-mesh pool and downloads without garment source PNGs merged: three buffers allocated at world entry handed out as ranges (82.5 MB, planned for 17 near at the largest dressed size 3.9 MB), no buffers made when a person arrives; scripts/lib/release-files.js is now the one list for the bundle, the data archive and the data manifest (each download 154.3 MiB smaller; the manifest now names models, textures, sounds and licences it used to miss). Agent questions settled by the coordinator: keep 82.5 MB; keep shipping the thumbnails. The bundle step change runs for the first time at the next release: watch the three platform bundles and the data archive.


## 2026-11-10

**Decision:** Operator on the night's coordinator calls (default outfits, 1024 px garment textures, our own BC7 encoder, the reserved texture and mesh pools): "These are good for now." New standing rule (CLAUDE.md, memory feedback_graphics_settings_explained): every graphics setting says in words what it changes and what it costs on this PC; texture quality levels are data (he named "1k, 2k, 4k, 8k, whatever"), a level whose source art does not exist is left out or says so. Queued after rung 2b: (1) a garment texture resolution selector up to each garment's source size (MakeHuman sources reach 4096, so 2k and 4k; 4k for all 46 is GB-scale in BC7, so the higher levels come as an optional download pack from a release asset, each level showing download size and video memory); (2) an audit of every Settings > Graphics control against the new rule. Add his words to character-animation.md section 16 at the rung 2b merge (the agent is editing that file now).

**Why:** Operator 2026-11-10: "I want to make sure when people change graphics settings they know what they're actually changing."


## 2026-11-10

**Decision:** Character rung 2b merged: interactions as data (sit, lie, ladder through the hatch, workbench, door hand), motion warping, two grip sockets with per-finger grips, look-at, true first person (Settings > Gameplay: Show my body in first person; Reduce motion), pitch and act over the network through one clamping reader. In-game drawn-mesh contact 0.0 to 1.9 cm; red twins fail in the game. Rung 2 is complete. Two operator questions asked (hand-opened hinged doors at ~0.9 m; feet planted vs dangling on high seats), each with a recommendation.


## 2026-11-10

**Decision:** Garment texture levels and the Graphics audit merged (45a77602f): levels as data (512/1K shipped, 2K as an optional pack, 4K offered only once colour art that large exists: none of MakeHuman's colour maps reach 4096), every Graphics control followed by a cost line (measured live, worked out, a download size, or nothing measurable with the reason), docs/design/graphics-settings.md with the 55-row audit, BUG-291 (wrong star catalogue size and missing descriptions). assets-garments-1 uploaded (--latest=false): humanity-garments-2k-v1.tar 268,460,032 bytes, digest matches the compiled-in SHA-256. Coordinator calls: 4K waits for real art; picking 2K downloads without a second confirm; the 12.5% card-memory warning stays.

**Why:** Operator 2026-11-10: the texture selector and "know what they are actually changing".


## 2026-11-10

**Decision:** Operator answers after rung 2b: hand-opened hinged home doors at about 0.9 m (sliding/corridor doors and sprinting keep 2.6 m): "Sure." High seats: "Dangle otherwise the character's butt clips down through the seat or we stretch the character." Recorded in character-animation.md section 17; the rung 2b agent resumed to build both.


## 2026-11-10

**Decision:** Operator: "I've also noticed player characters and furniture don't see to have shadows." Coordinator finding: room lights aboard cast no shadows at all (no shadow code in light.rs; a 2026-09-24 scout report says so), so indoors nothing casts one; whether bodies and furniture cast the SUN shadow is contradictory in the docs. Dispatched a shadows agent (wk-shadows.txt): measure from pixels, plan the whole feature in a new local-light-shadows design doc (the agent writes it) (shadow-mapped local lights in an atlas, contact shadows, ray-traced later), build rung 1 (the most important room lights shadowed, every opaque caster including skinned bodies and furniture), a Settings > Graphics control with its cost line. Running alongside the small rung 2b follow-up (doors by hand, feet dangle). Operator also noted the release waits until midnight: use the hours.

**Why:** Operator 2026-11-10; realistic-first.


## 2026-11-10

**Decision:** Operator asked: "Is there anything else renderer related that we're missing?" Coordinator audit from the code (not memory): NO anti-aliasing of any kind (billboard_bake.rs: "this engine has no MSAA anywhere"; no TAA, no motion vectors, no upscaling or render scale); no local-light shadows (shadows agent running); no specular reflections indoors (no SSR, no reflection probes; room probes carry irradiance only); no skin subsurface scattering, cloth sheen or clearcoat; no decals; light intensity is a multiplier, not photometric units; no HDR display output; no parallax/displacement; no DOF or motion blur; characters' eyes and teeth not converted. Present: sun shadows with cascades, bloom, exposure, AO, bounced room light, atmosphere, clouds, light shafts, ocean, particles. Plan: after the shadows agent, one agent writes the whole renderer gap plan (each gap's 2030 technique, budget on the RTX 4070 and an RX 580-class card, its Settings control with a cost line, build order; anti-aliasing with motion vectors likely first, as upscaling, hair and foliage stability depend on it); the building waits for the weekly reset (2026-11-13 03:00 UTC).


## 2026-11-10

**Decision:** Rung 2b follow-up merged: hand-opened hinged doors (reach from 0.9 m, swing within 0.40 m of the handle; sliding/corridor and sprinting keep 2.6 m) and legs hanging from high seats (thighs 3.5 cm into the seat, soles 9.2 cm clear on the female chair vantage; red twins fail). Coordinator calls: doors swing away from the opener until rung 3 can play a pull with a step back; the skirt sagging ~8 cm through a seat waits for the cloth work.


## 2026-11-10

**Decision:** Operator paused work (~18:45 Pacific) to play video games with his family. Loop stopped; the shadows agent told to commit its work in progress and stop (resume it with its WIP commit when he says go); no release tonight until he resumes. Merged and waiting for the next release: the look, its texture and mesh pools, rung 2b and its follow-up, the texture levels and Graphics audit.


## 2026-11-10

**Decision:** Shadows agent paused cleanly with WIP commits in worktree-agent-ac879d22d61b7822e (c86f962c5 step 1 measurements, c2781f99c rung 1 WIP, committed --no-verify because of the pause: final commits must pass the hooks). CORRECTION: on main NOTHING near the player casts any shadow, sun included (homes, furniture and bodies are never drawn into the sun shadow map; FEATURES.md was wrong, the agent corrected it); the operator's two screenshots (images 16/17) were the agent's own rig window during its off/on comparison, so the second one showed rung 1, not main. Rung 1 measured: storage room shadows from racks and a body (sun through the glass roof and the room lamp), a long soft body shadow in the Sahara, first-person shadow keeps its head; GPU about 0.6 ms for room-light shadows, CPU 4.7 ms (too high; the last two cuts are uncompiled). Next on resume: release build, its sh-run-all.sh comparisons, main before-captures, cut CPU under about 1 ms, section 10 of the design, gates. It added Dune (DuneSandbox-Win64-Shipping.exe) to scripts/lib/operator-apps.json in the WIP.


## 2026-11-11

**Decision:** Operator resumed ("Let's continue.") with new requests, verbatim in scratchpad wk-playhub.txt: the Play page becomes the hub ("MCP/overview") of every game page with dedicated sub-pages; "remove clicking play immediately starting the game"; music starts when HumanityOS starts; gameplay settings get more than two choices including Off (body heat, illness, etc.); the Inventory tightened and in the RGB tint sections. Dispatched: the Play hub agent (all five parts) and a FRESH shadows finisher from the paused WIP branch (per the new rule: no resumed agents). Cutting the look batch release now (Nov 11 Pacific).

**Why:** Operator 2026-11-11.


## 2026-11-11

**Decision:** v0.1555.0 released (the look, its pools, rung 2b and follow-up, texture levels and the Graphics audit, downloads without source PNGs). verify-runtime PASS 3/3 panics 0; lints and rig-tests green. Delivered to the operator's exe. The first release with release-files.js in the bundle step: watching every platform job and the mirror.


## 2026-11-11

**Decision:** Play hub, music at start, gameplay levels with Off, and the Inventory in tint sections merged (all five of the operator's 2026-11-11 requests). Coordinator calls on its questions: Death Off = cannot die (health stops at 1); music at start plays on pages until the first trip into the world (asked the operator whether he wants it the whole session); garden and ship modes into levels.json as a follow-up. v0.1555.0 confirmed on every platform and mirrored (14 files, 10m11s); release-files.js bundle step worked on all OSes.


## 2026-11-11

**Decision:** Shadows rung 1 merged: shadow atlas for the 8 most important room lights (Simplified 4) and a near sun tile; casters include structure, furniture, bodies, card hair and the first-person twin. Pixel-measured shadows on every vantage; Full costs CPU 1.0 to 2.2 ms and GPU scene +1.2 to 2.2 ms on the RTX 4070. Defect found and queued FIRST: Off still costs 0.2 to 1.0 ms of scene pass (the lookup compiled in), and the Settings cost line does not show it; rung 1b (a) rebuilds pipelines without the atlas at Off. Also queued: home-shadow-metrics --gate stale criteria, 1b (b) deferred mask, 1b (c) clip-distance draws.


## 2026-11-11

**Decision:** v0.1556.0 released (shadows rung 1, the Play hub, gameplay levels with Off, music at start, the Inventory in tint sections). verify-runtime PASS 3/3. The Linux build first failed on a GitHub/Azure DNS outage (apt could not resolve azure.archive.ubuntu.com, also failing Verify's native-linux job); macOS compiled the non-Windows code; re-run after 30 min passed and the mirror published 14 files (22m00s). No more releases today (two on Nov 11). Usage 93%: nothing new until the weekly reset (2026-11-13 03:00 UTC).


## 2026-11-11

**Decision:** Operator answers: start-up music "Play on the app pages as well." (all session, not only until the first world entry); Ministral 3 3B download: "Yes" (fetching Mistral's own Q4_K_M GGUF to E:/HumanityOS/ai-src/ministral-3-3b, expected 2,147,023,008 bytes, LFS SHA-256 9ed150d4...fc5f8, unchanged since the finding; Hugging Face robots.txt Allow: /). Music change queued for after the reset (no release possible before Nov 12 anyway): the clean shape is ONE switch, Music on the app's pages, default on, playing from the app's start all session, with music_at_start and the opening/entered_world input removed (no two switches meaning the same thing).


## 2026-11-11

**Decision:** Merged a4c4b01f6: ONE music switch (Music on the app's pages, default on, from the app's start all session; music_at_start removed) and Ministral 3 3B set up as the characters-rich model (the pinned llama.cpp runs mistral3 unchanged; 2.2 s load, about 2.08 GB committed, 12-14 tokens/s writing at 4 threads). Its four files uploaded to assets-ai-1 in two parts (part limit now 2,000,000,000 bytes), each GitHub digest matching the catalog. Coordinator calls: two parts (a 0.02% margin under GitHub's 2 GiB is too thin); the mistral-v7-tekken template fix waits for rung 3's engine package. The agent left a scratch engine build at C:/mmt that its guard would not delete: told the operator (safe to delete), not deleted on the agent's behalf. Ships in the next release (Nov 12).


## 2026-11-11

**Decision:** Operator asked for screenshots or videos ("the sim test of the AI running around ... the different AI modes"). 12 clips filmed on the v0.1556.0 exe with `just clips` into C:/Users/Shaos/Videos/HumanityOS clips/20261111-225612 (16x9, 9x16, master, still, captions in clips.md): the crowd and the stairs each in Realistic and Simplified animation (the stairs pair shows the difference plainly), sitting on a couch and a high chair, the ladder through its hatch, the door by hand, two face-slider sets, the mushroom room at night with shadows, first-person legs. Found: BUG-292 (detail-slider faces show banded shading, ridges at full values); the dev crowd walks through furniture; no truly high seat in the home to film. clips.json shots and a make-clips.js fix (a list final_showcase sent step by step) merged.


## 2026-11-11

**Decision:** Operator asked how players talk to characters and proposed an intro greeting (verbatim in game-setting-and-intro.md 10.2). Coordinator proposal sent for his decision: TALK CARD (exists with written lines): name, job and what they are doing; their line; choices from data per character (Talk about: the ship, their job, the cause, directions; Work: quests; Trade if they trade; Show me the way; Goodbye), all written so they work with no AI; with AI installed a Say-anything box whose replies can trigger only the same granted actions, AI-tagged; computer voice reads lines only if installed, always subtitled. INTRO: fellow passengers are new volunteers (exploring, colonizing, building, defending) with written chatter; the Captain speaks once over the transport address system; a Welcomer meets you at the bottom of the ramp ("Project Universe is lucky to have another volunteer"; the ship has no name yet) and points to the Arrivals desk. Questions asked: Captain in person or address + Welcomer (recommended), players name the mothership by signed vote (recommended), Project Universe as the in-world volunteer programme (recommended). Crowd clip agent dispatched (about 100 people, the largest open public space, tiers visible).


## 2026-11-11

**Decision:** Operator answers on the intro (game-setting-and-intro.md 10.3): Captain over the address system plus a Welcomer in person, agreed; Project Universe as the in-world volunteer programme, agreed; the mothership named by a signed long-form poll later, with a placeholder name now. Name and prefix to choose together. Coordinator options sent: prefix UHS (United Humanity Ship, matching united-humanity.us); names with weight that every culture can share: Ne Obliviscaris (his clan motto, "forget not"), Kintsugi (broken things mended with gold), Pale Blue Dot (Sagan), Sankofa (Akan: go back and fetch what was left behind), Olive Branch; candid note on Crown of Thorns (one faith's symbol, and the reef-eating starfish of the same name).


## 2026-11-11

**Decision:** The mothership's placeholder name: UHS Kintsugi (United Humanity Ship), motto Ne Obliviscaris. Operator: "We'll go with your recommendation for now. The UHS Kintsugi with the motto Ne Obliviscaris." Recorded in game-setting-and-intro.md 10.3. The signed long-form poll may keep or replace it later; the intro's Welcomer says "Welcome aboard the Kintsugi."


## 2026-11-12

**Decision:** v0.1557.0 released (the one music switch from the app start, Ministral 3 3B in Settings > AI, BUG-292 fixed: a fold guard in the per-person face build). verify-runtime PASS 3/3. Usage about 96%: holding for the weekly reset (2026-11-13 03:00 UTC). After the reset, in order: shadows 1b (Off free), the renderer gap plan, the fruiting tent fix, gameplay levels follow-up, AI rung 3 with the intro on the UHS Kintsugi (Captain over the address system, a Welcomer, Project Universe), the hangar and Concourse built out.


## 2026-11-12

**Decision:** Planning the week after the reset (operator: "one of the main things is we still need to get the full ship generating so we can actually get good videos/screenshots"). Proposed order: (A) the mothership master plan rungs, one agent each, in sequence: rung 1 the wipe and Neighbourhood 1 flat, rung 2 Drum 1 rolled, rung 3 sectors and neighbourhoods as data with the generator, rung 4 arrival (the bow, Hangar Bay 1, the Arrivals hall and desk, the transport); rung 7 civic (Concourse) after. (B) on rung 4: the intro on the UHS Kintsugi and AI rung 3 talking characters, voice (rung 5) after. (C) for video quality in parallel: anti-aliasing (TAA with motion vectors, the renderer plan's first item) and a crowd that walks somewhere (paths, avoiding furniture and each other). (D) small: shadows 1b Off free, the fruiting tent, gameplay levels follow-up. Asked the operator the master plan's two open questions before the wipe: 5 (what of today's home to keep: recommended the homestead design whole as the template, minus the train platform, ramp and teleporter pair) and 6 (keep his character and move his car home).


## 2026-11-12

**Decision:** Weekly usage reset (operator: "Usage reset 3ish hours ago. Let's start developing."). Dispatched six agents on disjoint file sets with lean briefs (scratchpad wk-*.txt): the mothership research pass (wk-research-ship), the music genre selector with electro swing at 128 BPM (wk-genre), shadows rung 1b: Off free, CPU, gate criteria (wk-shadows1b), AI rung 3: the talk card and the ai-talk rig with the Ministral template fix (wk-ai3), the gameplay levels follow-up (wk-levels2), the renderer gap plan document (wk-renderplan). Mothership rung 1 (the wipe and Neighbourhood 1) waits for the research pass and the operator's housing choice; the fruiting tent waits for shadows 1b (shared material code).


## 2026-11-12

**Decision:** Renderer roadmap merged (e2e5405d1): TAA with motion vectors and our own upscaling first, then reflections, skin/cloth/eyes, real light units with exposure, bloom and HDR after the single tonemap, then decals and the rest. Audit corrections: bloom built but never called, exposure fixed per shader, no reflections outdoors either, AO covers only the planet layer. Six operator questions asked (DLSS/XeSS/FSR 4 optional download: recommended no before v1.0; TAA on by default: yes; render scale default native; DOF and motion blur off by default; does he run Windows HDR on the TV; accept a one-time re-tune when lights move to real units).


## 2026-11-12

**Decision:** Operator answers: renderer roadmap scope "properly fully develop everything and include everything" (all gaps built in order); no DLSS/XeSS/FSR 4 before v1.0; TAA on by default; native resolution with no upscaling by default (he runs 2560x1440 at 120 fps; upscaling built as an option); DOF and motion blur off by default; HDR output as Automatic (he could enable HDR, his brother's OLED laptop has it); accept the one-time light re-tune. Town names: each housing sector starts with a plain default name (style and number, e.g. "Barracks Housing 455B") and only its residents may rename it by signed poll. Danger: real skills first, fantasy later. Our own walkers only ("Only what we can legally use"). Recorded in renderer-roadmap.md and mothership-master-plan.md 1.4.


## 2026-11-13

**Decision:** Mothership sizes research merged (518b37f97, docs/reference/research/2026-11-13-mothership-sizes). Twelve decisions put to the operator with recommendations (README end): housing ladder (all five tiers; barracks as General Services), homestead plot 34 x 55 m plus a 21 x 34 m one-person homestead, transport classes S/M/C/H, bay counts per population and four mooring masts, an R44-size four-seat private craft per 20 people, three RITM-200N-class reactors for Drum 1 (two eVinci-class for a lone first sector), the herd (hens and bees in orchards, fish, rabbits, a few goats), the shield dose target (20, 5 or 1 mSv a year: 7, about 10 or about 13 t/m2 of water), steel for Drum 1, a cloth row (4 kg a person a year), colony module 5,000 with a gene bank, a breeze plus gusts for trees.


## 2026-11-13

**Decision:** Operator approved all twelve research recommendations ("I'm happy with your recommendations for all 12 things. Let's go with those."), the shield at 5 mSv a year (about 10 t/m2 of water), plus an upgradeable hangar spot (four-seater, then 12-seat, upward to craft for a 100-person PvE expedition). Recorded as master plan 1.5. This unblocks master plan rung 1 (the wipe and Neighbourhood 1); the homestead template is the 34 x 55 m Fibonacci rectangle (draft C) rather than today's design, and his character is kept and his car moved home (question 6's recommendation), both stated to him so he can redirect.


## 2026-11-13

**Decision:** Operator redirected the homestead design: "What if we instead go the route of figuring out which rooms we actually need. Like they're unique enough to justify their own room. Like the kitchen or bedroom." The design agent was re-scoped to phase 1: a room program from needs (each room justified, merges explained, sized from the research standards), per tier, with 2D drafts on the decided plots; Fibonacci only where it fits. Its report comes to the operator before any design data or the wipe.


## 2026-11-13

**Decision:** Merged: electro swing at 128 bpm with the style selector renamed genre everywhere (0ad64e871; five CC0 recordings from the approved VSCO 2 CE and Karoryfer libraries in the core set; finding 2026-11-12-music-genre-copyright), the shield at 10 t/m2 through the sheet, master plan and closed-loop test (08248b3a4: mass a person doubles to about 5,220 t, ship counts unchanged), the music build test made load-tolerant (74c77df14). Asked the operator: download the Martin HD-28 steel-string SFZ (CC0, sfzinstruments/Discord-SFZ-GM-Bank) for the manouche guitar part, rec yes; a fuller winds pack as a later release asset, rec yes. Seen: the ship's own genre measures about 2 LU under target with the installed packs (BUG-266 family).


## 2026-11-13

**Decision:** v0.1558.0 released (talking characters with engine 1.1.0 uploaded to assets-ai-1, electro swing, pulleys rung 1 on the Calculator, crowd navigation rung 1, gameplay levels for the garden, room light shadows Off free plus BUG-293, reuse switch on clouds, room probes, atmosphere tables and grass). Checks on the release exe: 6,023 lib tests, lints, 1,705 rig tests, verify-runtime 3/3 panics 0. Delivered (check-delivery OK). Merge lessons: grep merge output for CONFLICT before backgrounding gates (reuse.rs conflicted and the first gate run compiled conflict markers); two merges together pushed src/gui/mod.rs over its 4,800-line budget (TalkCard::on_e moved out).


## 2026-11-13

**Decision:** Operator answers after v0.1558.0: room program approved as drawn (five people, four bedrooms, upstairs over the quiet wing, one-person living-kitchen-dining as one room, a hive per homestead, vehicle bay 2/1, lit greenhouse plus orchard beds, row house drafted next); crowds navigate by default and the player stops at furniture ("We want the ship to feel alive"); real place names in the characters' prompt, CB-7 stays trader; pulleys get lighter pullers and a gravity choice; the Martin HD-28 CC0 download approved, more instruments from the approved libraries wanted; music variety by seeds (a piece per seed, a new piece every few minutes); BUG: switching genre took about a minute. Asked: how thick the drum and shield are, a better way, magnetic shielding (research); why shadows cost CPU (answered: draw commands; the GPU-driven route proposed).


## 2026-11-13

**Decision:** Merged: reuse part A (537fd4858; BUG-294 backstop in wave troughs, BUG-295 tree sliders, BUG-296 stock piles; tests/reuse_switch_lint.rs with a 56-pair backlog that only shrinks) and the active-shielding research (4dbe66f8b: steel 17.5 cm, water 10 m, about 37 Mt; magnets save little at drum scale, the floor credit saves more; chart shield-curves.svg). Asked the operator: drop magnets from the drum (rec yes, keep for small craft), credit the floor after a transport calculation (rec yes, data stays 10 until then), an OLTARIS account (account creation is his: rec he registers), a slag layer later, active shields for small craft later. Queued: reuse part B (the lint backlog incl. terrain patches, renderer cloud caches after TAA, GUI and relay flags; atmosphere tables fast or on the GPU), shadows GPU-driven draws after TAA. Research running: instrument libraries and electronic genres.


## 2026-11-13

**Decision:** Merged: the converted-video cache replaced by streaming through ffmpeg (c8f50b666), the instrument library research (0fa4962e3), TAA rung 1a (0148b445b; gpu.taa 0.25-0.28 ms). Operator decisions: shield water in valved compartments; slag from the drones' mining packed on the hull, armour against agility a player vote per ship, slag to be an endless resource sink (research dispatched: a slag design document, in progress); all eleven library downloads approved with credit-only allowed in optional packs (download agent dispatched); deep dubstep first; OLTARIS registration is his (link given, he is signing up). Dispatched: GPU-driven shadow draws (his question: shadows should be on the GPU). Lesson: check a squash merge for CONFLICT before backgrounding its gates (it happened twice today on reuse.rs); ai::client_tests flake under load (NoHello within 10 s): a fix like the music test's is worth doing.


## 2026-11-13

**Decision:** v0.1559.0 released (TAA on by default, pieces by seed and the fast genre switch BUG-297, the player stops at furniture, real place names for talking characters, pulleys on any world, the frosted fruiting tents, video streaming through ffmpeg, reuse part A and its lint, BUG-294 to 296). Checks: 6,073 lib tests, lints, 1,705 rig tests, verify-runtime 3/3. Then merged: the homesteads as data with dev starts and the console room joined to the great room (a668dd72c), the eleven instrument libraries and six packs (6e64a53a4; packs uploaded to assets-instruments-1, digests match packs.ron; offered from the next release). Operator decisions: the Music page stays simple (export and edit elsewhere until later); slag vote rules (residents, majority, monthly, last choice kept when a vote does not settle), the jump charge grows with mass, a with/without armour toggle, surplus rock left at the asteroid, realistic residue ratios; the tent follow-ups approved (partial shadow, keep milky, blur behind film) after GPU shadows. Asked: the row house questions (2 bed for 4, 5.5 m frontage, low yard fences, own street).


## 2026-11-14

**Decision:** Merged after v0.1559.0: full-length instrument packs (f7ce0f3fe, seven packs 649 MiB uploaded to assets-instruments-1, digests verified), GPU-driven shadow casters (b385c2118: cpu.shadow_local -20 to -43% in four views, the 0.3 ms target not met; next recommended: bodies and cutouts on the GPU path), the Music page (73f8ed8d6, with a snapshot-only export folder placeholder so no committed picture carries the home folder). Operator: row houses in several layouts for several households (two-bed first, three-bed, couples share, friends share), an open green by default with fences residents choose, 20 GB fine for instruments. LESSON: never brief an agent to merge another agent's unsquashed branch; once that branch is squash-merged to main, the squash merge applies the work twice (the full packs merge duplicated a type and conflicted in 14 files; fixed by taking the branch's version of every file it changed). Brief agents to merge origin/main only, after the other branch has merged. Old v1 pack files stay on assets-instruments-1 until a release naming v2 ships; ask the operator before deleting them.


## 2026-11-14

**Decision:** Operator on pacing: "We don't need to slow down, unless we're wasting usage on redundant things that we wouldn't otherwise waste usage on." (memory feedback_usage_budget_pacing updated). Merged BUG-298 (1b2063d9e: crowded chairs pulled out, more than 55 of 182 seats fixed). Dispatched: tent film follow-ups (partial-caster transmittance atlas, blur behind film), sample streaming and pack memory in Settings, reuse part B (lint backlog, atmosphere tables fast or on the GPU), TAA rung 1b (hashed alpha hair and foliage); running before them: row houses as data, the genre pass plus E1-E2 and deep dubstep.


## 2026-11-14

**Decision:** Merged conflict magnets and flakes (8f903ef40): just rig-tests and just lints now DISCOVER their files (scripts/rig-tests.js, run-lints.js --all; excludes with reasons in scripts/test-discovery.json), so no agent edits a Justfile list again; seven orphaned tests that ran nowhere now run. i18n-add inserts keys sorted within their group (a real three-way merge test proves two additions no longer conflict). orchestrator.md section 8: regenerate a generated file on conflict, never hand-merge. Eight timing flakes fixed with red evidence (audio budget, mirror lock, server-files and relay-follow hang guards, music build, span CPU time, ffmpeg deadlines, tasks-mine-web). wk-common KNOWN TRAPS updated.

**Why:** Operator 2026-11-14 asked to cut redundant usage; the Justfile line and en.json group ends were the top merge-conflict magnets, and timing flakes cost every agent reruns.


## 2026-11-14

**Decision:** Operator on the game activities ("minigames"): hunting and butchering are IN: "I rather teach everything even if we don't use the skills in real life because, at least then we understand what our ancestors went through to get us to where we are today. They're too valuable to leave out." Build order confirmed, sinks first (cooking for the harvest, repair for tool wear, smelting for drone-mined rock): "Sounds fine. They all need to be developed eventually." Recorded in docs/design/educational-gameplay.md (Teach everything) and memory feedback_teach_everything. Dispatched the activities catalog agent (a design doc named activities, a data file of activities, a lint), statuses checked against code. He asked whether all ~70 activities should be crates: answered no, a folder per activity in humanity-systems, family crates only when big with a clean interface.

**Why:** His question: "what are all of the minigames that make up our one game?"


## 2026-11-14

**Decision:** Merged the genre pass, electronic rungs E1/E2 and deep dubstep (f867f07c7; BUG-299: pieces keyed by genre list position, now by id hash) and temporal anti-aliasing rung 1b (e3d364fcc: hashed alpha for card hair, far tree cards and level crossfades; the player's fringe shows on a planet; hair 0.05-0.08 ms cheaper). Decided on 1b's questions: near leaves try hashed alpha next, kept only if measured steadier while walking than the hard cut; the hair's true-coverage shadow is a later rung; the far tree cards not drawing in any arm (predates 1b) went to a new agent with a red-first zero-cards check. Music agent's questions: the wavetable oscillator (E5) comes next so the AKWF waves sound; deep dubstep's intro 4 LU under the drop is kept; the choir's one-in-three weight stays until heard with the choir pack. Operator saw rig boots cycling scenes: dispatched invisible rig boots (DWM cloak, no taskbar button) plus a machine-wide boot ledger; that agent's test window once landed on top of his active window, now banned in wk-common. Also added to wk-common: one boot per side, all vantages in it.

**Why:** Merge on report; the operator asked whether all the boots need to run and saw them on his screen.


## 2026-11-14

**Decision:** Operator decisions, verbatim in docs/design/activities.md section 6 and memory: all combat forms eventually (PvP arenas first as the gear-balance proving ground; PvE humans vs non-humans; sport combat); point defense against debris and invasions, human raiders as drills; no skill cap, a proper base set with leveling and effects first; alchemy renamed chemistry; fishing/hunting/foraging separate; prop skills split by prop. Skills design agent dispatched. Everyday suite (Microsoft gap): email third party for a long time (bridge later, better than Thunderbird), organisation tools high priority, forms and surveys early, office docs eventually for in-game screens, authenticator later, translation last, native Android app wanted; split every plan into cheap-hardware-today vs needs-funding. Platforms: 'Let's aim for free.' Gap and platform agents dispatched (everyday-suite.md, platforms.md with a dated distribution-costs finding).

**Why:** His questions on minigames, Microsoft's outage and running on every device.


## 2026-11-14

**Decision:** Merged: tent film partial shadows and blur (966126332), the activities catalog (b7ec97369: 93 activities, 26 live / 35 partial / 15 designed / 17 idea, with a lint), sample streaming (9e0c21ef5: full Steinway 452 to 14.6 MiB, bit-identical; conflicts with the genre pass resolved by hand so multi-voice choir parts stream too), Row Street row houses (b6f02228c: four layouts, open green), hidden test boots and the boot ledger (8278f84f7: DWM cloak plus tool window, never for human or non-quiet launches). Lesson: after resolving a conflict, a native --tests compile (just test-lib builds it) is needed, not only the relay --tests check; BlockParams gained fields in the genre pass and two streaming tests still used the old initializer.

**Why:** Merge on report.


## 2026-11-14

**Decision:** Released v0.1560.0 overnight while the operator slept (98bd64133; verify-runtime PASS 3/3, 6165 lib tests, 1791 rig tests, lints; delivered, check-delivery OK). Also merged before it: reuse part B (eb4d43ee0, BUG-300), the everyday suite gap analysis (d06747854), platforms and a dated distribution-costs finding (7be2bf4fc), the skills proposal with alchemy renamed chemistry (050ebb6bf; it also resynced the Library ROADMAP copy that d06747854 left stale; ship.sh now refuses a stale Library). Waiting to merge: music E5 (wavetable, supersaw, PWM, 808/909 drum machines), shadows rung 3 (targets not met; rung 4 brief wk-shadows4.txt from its handoff), far tree cards BUG-301 (no release ever drew them; the card floor costs 7-10 ms GPU at the default 1,500 m; kept on, a card-stage perf pass next). Row Street follow-ups finishing in the same worktree (a41 agent). Decided: keep 808/909 style names (genre vocabulary); supersaw and wavetable pad wait for E6 genres; trust_scores table removal goes to migration-guard later.

**Why:** The operator went to bed giving the PC full attention: 'You have my PC's full attention to develop HumanityOS.'


## 2026-11-14

**Decision:** After v0.1560.0: merged music E5/E4 (cbda6642f), far tree cards BUG-301 (ec0e82dc2), shadows rung 3 (47658aab9). Dispatched: the window_event split step 1 (wk-split1.txt; src/lib.rs is HELD for it, written into every new brief), the far tree card perf pass (wk-cardperf.txt), shadows rung 4 (wk-shadows4.txt from the s3 handoff), a critic over the v0.1559.0..HEAD batch's seams (streaming x genres x E5, the three-agent pbr shader, reuse lint vs later merges, hidden boots vs focus, Row Street vs crowds), music E6 genres and E3 effects (wk-e6.txt), organisation tools plan and rung 1 (wk-orgs.txt; operator: 'This definitely sounds high priority.'). Row Street follow-ups finishing in their own worktree.

**Why:** The operator asleep with the PC at full attention; keep every disjoint lane busy.


## 2026-11-14

**Decision:** Released v0.1561.0 (59d1ccf87; the day's second release): BUG-301 far cards, E5 synths, shadows rung 3, Row Street lighting and gardens (73b817e7a), the critic's BUG-302..304 (3ed5c9892), BUG-305 film blur off-screen panic (28c4e238c, fast-forwarded), the window_event split (dfb780e2e: lib.rs 16,478 to 2,327, 39 frame_* stages), and the crate-layers fix for BUG-302 (e5dce4d1f). verify-runtime PASS, verify-falls 88/88; verify-storeys 74/76 failing identically on v0.1560.0 (pre-existing; storeys agent dispatched). Lessons: run the whole `just lints` recipe (check-crate-layers is not in run-lints --all; ship.sh now runs it and check-library-fresh); after a conflict merge compile native --tests too. Waiting to merge (tomorrow's release): music E6+E3, organisation tools rung 1, shadows rung 4. Running: far card perf, neighbours' yard shade, storeys.

**Why:** Two releases a day maximum; the batch passed its rigs.


## 2026-11-14

**Decision:** LICENCE: the operator chose plan B of docs/reference/findings/2026-10-25-licence-options.md: AGPL-3.0 for code, CC BY-SA 4.0 for the Library and docs, CC0 kept for plain data. His words: "Really sounding like we need to switch from CC0 because, it keeps getting in the way of various things we could benefit from." then, after the recommendation, "Let's do it." On releases already made staying CC0: "I'm not really worried about old releases staying CC0. We're going to be developing so much that no one would want to save an old pre-release build." (The community vote was never posted; nobody replied on his Discord.) Also decided today: skills.md approved whole ("I'm happy with the list. I'm happy with all your suggestions in the skills.md."); organisations: Sponsor-a-Can first, guilds retire ("Agreed."); Android rung 1 go ("Yeah, I'd like to try it on my phone."); music: one place chooses what plays. Merged: music E6 (7f78eb33b), organisations rung 1 (cbfe95cb4). Dispatched: skills rung 1, Android rung 1 (GitHub runners, no local downloads), one place for music, the licence switch, the GPU test hang fix (cause: NVIDIA OpenGL loader-lock deadlock because test code used wgpu Instance::default with every backend).

**Why:** Operator decisions at noon on 2026-11-14.


## 2026-11-14

**Decision:** PAUSED for the operator to game with his family ("Can we safely pause work so I can game with my dad and brother?"). Merged before the pause: storeys BUG-306, yard shade BUG-307, licence plan B (ab0f0efa5) and the honest link checker, GPU test hang BUG-308 (022786112), shadows rung 4 (ed170209e), far card cull (a8473d2a2), build slot deadlock fix and stack dumper (b11cf5af5; wrapper reinstalled), one place for music (d40fa818a), skills decision record (d36c2b068). STAGED in C:\Humanity's index, gates stopped mid-run: the homestead fixes (worktree-agent-a6457ff1290828694: BUG-309 furniture flush, BUG-310 glazing bars, rig furniture guards); re-run its gates on resume. Paused agents (each wrote .claude/handoff/ notes in its worktree): far tree cards rung 2 (a8243e0200a27f1ba), model inspector rung 1 built (worktree-agent-a5082fe3ec96235bd: needs a clean verify and the relay check), room finishes rung 1 built (worktree-agent-aef5d11d88d5cc1cf: needs verify, night boot, verify-runtime, two snapshots), skills rung 1 with all 103 review corrections applied (worktree-agent-a211bfbdbd2623487: one rig test failing, unnamed). Also finished, waiting to merge: Android rung 1 (worktree-agent-a5e775aa8c4fdba70; never compiled for Android; APK signing key and app id questions put to the operator once). Queued: furniture boxes vs models fix using the inspector's report (12 of 61 rows off), a flake-fix pass (video, ai client, music budget, choice-web), model_yaw field (inspector rung 2).

**Why:** Operator's PC needed for gaming; resume when he says so.


## 2026-11-15

**Decision:** RESUMED (operator: "Let's resume"). Homestead fixes merged after re-running gates (e7afa6f49: BUG-309 furniture flush, BUG-310 glazing bars, rig furniture guards). The four paused agents resumed with decisions: inspector (a model lying across its box gets a model_yaw data field in rung 2; the catalog report starts failing once the furniture fixes land, with a short list of known exceptions), room finishes (keep the torus skirting with a plaster cove in white and oak in the study; crown stays under glass slabs; wood grain takes the material colour in rung 3, measured; trim stays in the lamps' shadow maps while under the 5% bar), far cards rung 2 (DEFAULT_K 6, remaining docs and gates), skills fixer (name the rig failure, merge main, re-render profile_skills). New: flake-fix pass 2 (wk-flakes2: video, music budgets, ai client, dm_rate, net_live, choice-web). Next: merge Android rung 1, then the resumed agents as they report, the furniture box fix after the inspector, release v0.1562.0 today.

**Why:** Pick up exactly where the pause entry said to.


## 2026-11-15

**Decision:** v0.1562.0 RELEASED and delivered (b216c060c): skills rung 1 with the 103 reviewed statements (9c30d35c5), organisations rung 1, room finishes rung 1 (8d3073256), model inspector rung 1 (740eb23ef), far tree card outlines (985f1ee40), Android rung A1 (2b9d922ea), homestead flush furniture and glazing bars (e7afa6f49), flake fixes round two with BUG-312 (710cca23d), the chat box fix BUG-311 (1acffa3ed: the bar measured the text box by its scroll area's inner_rect, 64 px, instead of the 21 px it drew; the who-can-read line exposed it; operator report on #fire-disciples). Checks on the release exe: verify-runtime 3/3, storeys 76/76, falls 88/88, co-presence 22/22 after its rig fix (912492684: figure_visible looked for the old teal box; the walker now wears teal skin and hair, FIGURE_MIN_PX 400), full lib tests 6,291 passed 0 failed with no flaky reruns beside two agents' compiles, rig-tests 1,832, lints. Also: the link card says 'No passwords on any server' and its mark no longer touches the headline (698dc6d18; a cold reader on Threads understood the product from the card alone); build-android.yml had a YAML colon error (73fb66a29, plus scripts/tests/workflow-yaml.test.js); the first real Android build failed on MaybeTlsStream::NativeTls (bec0ed237 adds the rustls arms; without them a phone's chat socket would have stayed blocking); a hand-started run proves it. The chat footer the operator looked for on non-chat pages was never built (app-bottom-strip.md rungs 2-3): an agent is building it (wk-chatfooter). Furniture boxes vs models agent running (wk-furnbox, 11 rows, model_yaw, skirting-aware flush).

**Why:** Batch passed every runtime check; first of at most two releases today.


## 2026-11-15

**Decision:** v0.1563.0 RELEASED and delivered (b2ed61ac1), the second and last release of 2026-11-15: the chat footer (12e6b5248; default height raised 180 to 220 at merge on the builder's recommendation; off on the title screen; the unread count is other conversations' unread dots), furniture boxes matching their models (92c54320c, BUG-313: model_yaw, real-size rows, wall-backed pieces on the skirting, the catalog check now failing on an unexcused row, exceptions list empty), the Android rustls arms (bec0ed237; the hand-started Android build 43719372159 PASSED, a test-signed APK artifact exists). Checks on the release exe: verify-runtime 3/3, storeys 76/76, falls 88/88, co-presence 22/22, full lib tests 6,306 passed 0 failed, rig-tests 1833, lints. The furniture branch's co-presence 20/22 (privacy window over the walker) did not reproduce on main. Refused by the permission classifier and reverted: a daily schedule on build-android.yml (standing configuration; put to the operator as a question). Not done: the Rust 1.100.0 toolchain update (a download: needs the operator's OK). Queued follow-up: the family home's beds stand 0.5 m off the head wall by design (not wall-backed); real beds stand against it. Running: headless sim runner increment 1 (wk-headless1), organisations rung 2 (wk-orgs2), room finishes rung 2 (wk-roomfin2); their merges release tomorrow.

**Why:** The operator asked for the chat footer on non-chat pages that morning; delivering it before he wakes.


## 2026-11-15

**Decision:** Merged after v0.1563.0 (release tomorrow): headless sim runner increment 1 (06cf1fbd0: engine::sim_boot and world_sim::build, the homestead built with no GPU, tests/sim_gpu_free_lint.rs; increment 2 running, wk-headless2), organisations rung 2 (e5c1adaf2: changes as sealed-sender v2 DMs, causal prev with holding and checkpoints, transfer needing both signatures, guilds retired with their three relay tables dropped; the tables were EMPTY on both live relays, read-only count before merging; CLAUDE.md's removed-tables rule names them; a relay test broken since skills rung 1 fixed: lesson, run verify-relay after a merge that touches anything the server compiles, not only the relay compile check), room finishes rung 2 (7bcf87d98: casings mitred at the head, stools and aprons, chair and picture rails off until chosen, outer walls' own finish; the shower-room window moved 0.1 m). Server work: /guilds 301 to /orgs added to the live nginx on united-humanity.us (sites-enabled/humanity, a regular file, backup /root/humanity.nginx.bak-20261115-guilds) and public.guide (sites-available/humanity via symlink, same backup name), nginx -t, reload, verified from outside; public.guide follows RELEASES, so its old guilds page and tables go with tomorrow's release. Decided: organisations' checkpoints keep voiding an in-transit change by a member removed or demoted meanwhile (safe by default; the record shows it voided and it can be signed again). Open for the operator: whether joining an organisation gives its members a message pass past a friends-only setting (builder recommends a box on the accept card, the pass carrying only that organisation's change notes), whether living rooms and the study get a picture rail by default (changes the settled house style), the family home's beds 0.5 m off the head wall, the daily Android build, the Rust 1.100.0 download. Queued: an idle-machine cost reading for room trim (one noon pose read 6.5%), doorways check (wk-doorways running: the kitchen counter across a door, the stale 10-bedroom vantage).

**Why:** Batch for the 2026-11-16 release; both releases of 2026-11-15 used.


## 2026-11-15

**Decision:** Merged: headless sim runner increment 2 (a7baac935: frame_sim::systems_slice, `HumanityOS --sim soak` runs 7 game days in 0.45 s at the 600 s safe step, about 1.35 million times real time, the split-step and ladder tests, data/sim/step_tolerances.ron, Dev > Simulation 'Run a week'; BUG-314: air loads spawned at full draw billed 522 Wh at a 600 s first step), the doorways fix (a1b65153a: BUG-315 in docs/BUGS.md; the commit TITLE says BUG-314 by mistake, carried from the branch before main took 314: the BUGS entry is right; 19 doorways cleared in 7 homes, the cabin re-laid, every room walked into round its furniture, home vantages held to their rooms). Increment 3 running (wk-headless3: bridges_slice, FrameClock, a soak routine so the person drinks and eats). FOUND: the co-presence rig passes only on its long-lived sandbox, which answered the first-run privacy window long ago; on a FRESH sandbox (moved the old one to .probe-rig/copresence-old-20261115) it fails: 'clicked Use this privacy level but it is STILL drawn' (run 20261115-203629). Possibly a first-run bug every new person meets; agent running (wk-privwin): a person's click or only the rig's, since when, the fix, and the rig testing a fresh identity every run. Noticed: the kitchen's mixer tap draws a long pipe diagonally up to the ceiling (dw-after/dw-kitchen.png), pre-existing; the build-slot rig test flaked twice under load ('a linked crate's ledger line counts the linker's working set'), queue for the next flake pass.

**Why:** Batch for the 2026-11-16 release.


## 2026-11-15

**Decision:** PAUSED for the operator to game ("let's pause so i can game"). STAGED in C:Humanity's index, NOT committed, gates stopped mid-run: the BUG-316 fix (worktree-agent-a3d973f9a42580087; commit message in the branch's 6ed0eb607): a brand-new identity's privacy window was buried under seven garden notices released on world entry, and toasts as egui Areas took the clicks under them for 12 s; toasts are now painted (click-through), the same notice never stacks, world notices wait while a decision popup is open; verify-copresence starts every run as a brand-new identity (scripts/lib/rig-identity.js). On resume: re-run its gates (native and relay --tests checks, the privacy/toast/layers/notice/chat_footer filters, lints, rig-tests, doc links), a release build, verify-copresence on a fresh identity, then commit. Paused agent: headless sim runner increment 3 (af3d826ca6e316744, worktree-agent-af3d826ca6e316744: told to commit WIP and write .claude/handoff/h3-handoff.md; resume with RESUME). Release v0.1564.0 on 2026-11-16 with headless 1-3, organisations rung 2, room finishes rung 2, doorways, BUG-316, once verify-runtime, storeys, falls and co-presence (fresh identity) pass. The operator's open questions were put to him on 2026-11-15 afternoon (daily Android build, Rust 1.100.0 download, family home beds off the head wall, organisations friends-only pass, picture rail default, the cabin's new layout): don't repeat them.

**Why:** Operator's PC needed for gaming; resume when he says so.


## 2026-11-15

**Decision:** RESUMED (operator: "Resume"). Merged: BUG-316 (c5b4520bf: the first-run privacy window was buried under seven garden notices released on world entry, and toasts as egui Areas took the clicks under them for 12 s; toasts painted now, no repeats, world notices wait while a decision popup asks; verify-copresence starts as a brand-new identity every run: 22/22 on a fresh identity), headless increment 3 (1464cd08e: bridges_slice, FrameClock, door easing and the rigs poll out of the view, a soak routine as data keeping a person alive a week; its vacuum bug renumbered BUG-317 at merge, the branch handoff note left out). Running: headless increment 4 (wk-headless4), tooltip-layer overlays click-through plus dead bodies refusing food (wk-clickthru), remaining load-sensitive tests (wk-flakes3), skills rung 2 practice quality (wk-skills2). Release v0.1564.0 on 2026-11-16.

**Why:** Pick up where the pause left off.


## 2026-11-15

**Decision:** PAUSED for the operator to game with his dad ("Let's pause so I can game with my dad."). Merged since the resume: flakes round three (8e0d74ead: the build slot TreeWatch missed links shorter than its 200 ms listing, now the job notices each process; the per-voice and bass toolkit budgets on tests_cost; the build-slot wrapper reinstalled), BUG-318 and BUG-319 (6a27becee: six tooltip-layer Areas painted, layer_lint refuses new ones; a dead body refuses food). STAGED in the index, NOT committed, gates stopped mid-run: skills rung 2 practice quality (worktree-agent-a27f513b2aba8cbdb; message ready in the scratchpad msg-skills2.txt; flaky ledger conflict resolved keeping both sides). On resume: re-run its gates (native and relay --tests, humanity-systems, the skill/practice/library/profile/frame_sim/persistence filters, verify-relay, lints, rig-tests, validate-data, doc links, Library fresh), commit; RESUME headless increment 4 (a9eb89fbcfd81cab8: told to commit WIP and write .claude/handoff/h4-handoff.md). Decided on skills rung 2 questions: keep the first tuning and adjust as people play (the operator's own words of 2026-11-14), players as teachers opt-in sharing only chosen skills (safe by default) built later, the mining drone's plain XP is to be removed (skills.md section 4: a machine left alone trains nobody), the 56-guide map gets a review pass, no guide bonus on the website. Queued: the drone XP removal, the guide map review, the music genres budget test still flaked once (tests_e6 genres). Release v0.1564.0 on 2026-11-16.

**Why:** Operator's PC needed for gaming.


## 2026-11-15

**Decision:** Operator at 22:10: "We're at 95% so let's wrap up and submit what we've got and do a bit of planning before more dev". So: no new agents; finish skills rung 2 (gates re-running) and headless increment 4 (its agent running its gates), release v0.1564.0 just after midnight (both 2026-11-15 releases used), then a planning pass with the operator before more development.

**Why:** Weekly usage at 95%: finish, release, plan; no new fan-out until the week resets or he says otherwise.


## 2026-11-15

**Decision:** Operator answered five questions "Yes.": (1) a daily Android build: done now (build-android.yml schedule, the classifier had refused it unasked); (2) download and update the Rust 1.100.0 toolchain in a quiet window (rust-toolchain.toml pins PC, CI and both servers); (3) the family home's beds against the head wall; (4) joining an organisation gives its members a pass past a friends-only setting, a box on the accept card ticked by default, carrying only that organisation's change notes (recorded in organisations.md); (5) a picture rail by default in living rooms and the study (room-finishes.md section 10). He will look at the cabin's new layout later. He prefers to merge finished things before new work. Queued for after the wrap-up, in order: the Rust update (quiet window after v0.1564.0), the beds, the organisation pass, the picture rail default.

**Why:** Decisions recorded where each lives; no new agents in wrap-up mode.


## 2026-11-16

**Decision:** v0.1564.0 released and delivered (ee5ddc72c, tagged just after midnight to keep two releases a day). Posts: the week update (docs/outreach/posts/2026-11-16-update.md, v0.1558.0 to v0.1564.0) and the music generator post (2026-11-16-music-generator.md), Discord posts now end without the free-and-open-source sign-off (operator). A Library guide: docs/user/creating/music-genre.md. GOAL FOR THE NEXT USAGE RESET (operator: "Okay, then that's our goal next usage reset"): an open, editable score format (compare MusicXML, MIDI, LilyPond, ABC, MEI with licences), a dated finding on public-domain editions (Grieg's In the Hall of the Mountain King, Beethoven), a score player, and the Humanity Accord as instrumental music with the five-vowel choir singing its syllables and the line shown as it is sung ("I love that sing along idea!"). Recorded in PRIORITIES TIER 0 (above the sim runner, which continues after), music.md and memory project_music_scores_goal.

**Why:** His goal for the next reset; usage at the ceiling now.


## 2026-11-16

**Decision:** Axes: the engine stays Y-up, right-handed, camera forward -Z, a model's front +Z (glTF's and Godot's convention; every position in code and data uses Y for height); the operator asked which is better and the recommendation was to keep it and fix modder comfort with tooling and words; the axes table is now in docs/dev/adding-3d-models.md. New direction (operator: "we'll want to create an addon specifically for using blender to create stuff for HumanityOS ... The less chance to misspell something the better"): a HumanityOS Blender add-on, recorded as model-inspector.md rung 4b (empties chosen from inspect_conventions.json, never typed; the catalog box and collision shapes as objects; one-click export at metres, +Y up, front +Z; the inspector's report run before export; a dated licence finding first, since the code is AGPL and Blender add-ons must be GPL-compatible). Research running: MEI and Humdrum in depth (wk-meihum; the operator: "The fact you say it is overkill is why I want to know more about this option. We have plenty of usage for research.").

**Why:** Directions recorded where each lives.


## 2026-11-16

**Decision:** Community review of the site and repo (Discord screenshot): (1) on an iPhone 13 mini (CSS viewport about 375 x 812) most of the site works but some screens shrink to postage-stamp size and some controls (the maps page) sit off screen, unreachable; (2) hardcoded C:Humanity and C:UsersShaos paths (47 in src, crates, scripts, tests and the Justfile, git grep 2026-11-16) and Windows-only test assumptions stop it running on macOS or Linux; (3) the tracked .claude/settings.local.json pre-approved gh release, curl, ssh to the servers and clean-worktrees for anyone running Claude Code in a clone: FIXED now (a047d3d05, untracked and ignored; the operator's copy stays; the shared setup stays tracked, keeping his aim that people can learn from how the repo is run with Claude). MEI research merged (0c3667429): the verdict MEI as the stored score format, awaiting the operator. Queued for the reset, to be ranked by the operator against the music goal: the hardcoded-paths and cross-platform cleanup, and a small-phone pass of the website at 375 px (maps first).

**Why:** Reviewers' findings recorded; the security one fixed at once.


## 2026-11-16

**Decision:** Hardcoded paths, first pass (0ea86a5ad; its commit message lost two backslash-U paths to printf, cosmetic): launch.bat and make-shortcut.ps1 find the repo from their own folder, hdr-ab/abdiff.js resolves sharp from the repo root, boot_ledger worktree_name test uses forward slashes (it failed on macOS and Linux), the host-node snapshot fixture shows C:/Users/you. The rest of the 47 references are comments about the operator machine or fixed test strings that pass anywhere. Next pass at the reset: tests and scripts that assume Windows itself (tasklist, .exe names, the DX12 test device), then the small-phone pass at 375 px (maps first). The operator ranked the cleanup first at the reset with about 3% weekly usage left.

**Why:** A contributor could not run the project off this machine.


## 2026-11-16

**Decision:** Light fixes at the end of the week (the operator: "What else can we work on that's not too heavy?"): the Justfile runs on macOS and Linux (1dcd0e70b: bash by name, Git Bash only as windows-shell, PATH prefixed only on Windows), small-phone fixes on every page (f7d902df0 maps controls and the tip under the help button; 30dfe78ab Calendar, Inventory, Tasks, Settings; 068720fc6 the Calculator tabs, all 45 pages measured at 375 x 812, none cuts a control off now), the picture rail default in the living room and study (068720fc6), no Mining XP from the drone (40e61aad1, red then green), the family home beds against the head wall (33b9b6ea9). Also: OLTARIS approved for the operator; the run plan with a units warning (6ffee18a0: the registration said 5 to 20 g/cm2, the design needs about 1,000); a reply drafted for the PQC reviewer naming our real gaps (no forward secrecy, pure ML-KEM, seed-derived keys, young crates, no external audit). Remaining from the queue: the rig and build-slot tooling for macOS and Linux, the Rust 1.100.0 update, the organisation pass box, the guide map review.

**Why:** Usage nearly spent; small, verified steps.


## 2026-11-16

**Decision:** Security review from a contributor working in PQC (rbrasher), recorded and checked (1742705b0, docs/reference/research/2026-11-16-pqc-review/): the Solana Ed25519 key is the raw recovery-phrase entropy, the root of the PQ identity and all DMs (open finding in cryptography.md); the ML-KEM key cannot rotate; the KATs show web/native agreement, not FIPS 203/204 conformance; no cross encaps/decaps test; no advisory scan in CI. Plan, security-first at the reset: ACVP vectors + cross-implementation tests + cargo audit/npm audit; then the wallet key under its own label, X-Wing (X25519+ML-KEM-768) for DMs, KEM keys by index in the key card, forward secrecy; an outside review after. OPERATOR DECISIONS PENDING: (1) forward secrecy vs the recovery phrase restoring all DM history; (2) changing the wallet derivation changes wallet addresses (any funds moved first, by their owner). Cross-platform rig tooling feasibility written (860e77a73, docs/design/cross-platform-dev.md), queued for the reset.

**Why:** Security findings are work now; decisions that change what the recovery phrase promises are the operator's.


## 2026-11-16

**Decision:** Journal repaired: 100 entries had been added at the FRONT of recent_decisions (newest first, 2026-10-09 to 2026-11-16) while 198 behind them were oldest first, so just brief showed a 2026-11-07 entry as the last decision. Merged into one oldest-first timeline by date (each day's order kept); the rule is now written in docs/ai/orchestrator.md: append at the end, never unshift. System check the same evening: version in sync at 0.1564.0, deploys green, both servers' installed files match, relay up, disk 57%; the taskbar exe is behind main (the drone, beds and picture-rail changes since v0.1564.0).

**Why:** just brief must show the newest decision; a journal the next session misreads loses the why.


## 2026-11-16

**Decision:** just clean-worktrees removed 2 of 211 worktrees and refused the rest: every agent branch is SQUASH-merged, so its commits never appear in main's history and the script (scripts/clean-worktrees.sh) reads each as unmerged work; old worktrees also show the once-tracked .claude/settings.local.json as modified. --force-unmerged would destroy real work too, so it was not used. Fix at the reset (tooling): the merge step (the merge-agent skill, the orchestrator's squash merges) appends each landed branch to a ledger (for example data/coordination/merged-branches.jsonl: branch, squash commit, date), and clean-worktrees removes a worktree whose branch is in the ledger and whose only changes are the ignored settings file; backfill the ledger from the squash commits' messages.

**Why:** Hundreds of stale worktrees are context rot and disk; the cleanup must recognise how we actually merge.


## 2026-11-20

**Decision:** BUG-320: public.guide was unreachable on 80/443 for six hours after a reboot started a ufw that allowed only SSH (settings written 2026-07-20, never started until the reboot). Opened 80/tcp and 443/tcp after backing up the rules; the backup stream resumed. UDP 3478 (call forwarder) left closed for the operator. just brief now checks both servers from outside.

**Why:** An outside answer is the only check that sees a closed port; nothing watched public.guide from outside before.


## 2026-11-20

**Decision:** Operator: open the call port ("Let's get that open") and install public.guide's security updates ("Yes."). UDP 3478 opened on BOTH servers the documented way (HUMANITY_OPEN_CALL_PORT=1 in node.env, the provision script's exact rule in /etc/nftables.conf, nft -c then nft -f; backups in /root), STUN answered from outside. public.guide's redundant ufw retired (BUG-320's deeper cause: two firewalls). BUG-321: public.guide's unattended-upgrades matched no Debian archive; drop-in fixed it, 55 security updates installed, rebooted for the kernel, everything back. BUG-322: no TURN_PUBLIC_HOST made public.guide send callers to united-humanity.us; .env fixed on both, code fix queued (never fall back to another server).

**Why:** Calls need the forwarder reachable on each server, and each server must name itself; security updates had silently stopped on public.guide.


## 2026-11-20

**Decision:** Weekly reset (usage 0%). Wave 1 dispatched in worktrees: PQC cross-implementation tests + advisory scans (ACVP vectors wait for the operator's download yes: five internalProjection.json, ~16 MB, usnistgov/ACVP-Server 975de31), the wallet key under its own label, BUG-322 code fix + brief server warnings, squash-aware clean-worktrees, macOS/Linux tooling, the content policy + CSAM legal finding, forward secrecy + disappearing messages design, the website script policy (inline scripts out). Rust 1.100.0 installed on both servers and the PC, pin switched after this wave merges (SOP: never mid-batch). Emoji: the operator chose OpenMoji (CC BY-SA 4.0; 17.0.0 svg-color zip 5.4 MB awaiting his download yes). v0.1565.0 cut from main meanwhile.

**Why:** THE RESET'S ORDER in PRIORITIES; disjoint files so the agents run in parallel.


## 2026-11-20

**Decision:** Operator: "Yes. I don't mind credit required materials being in the main pack." (CC BY scores may ship in the core set, credited; loosens the 2026-11-13 optional-packs-only rule for credited material). Mutopia files 1, 5, 8 downloaded (piano Mountain King, Fur Elise, Symphony 5 i; .ly sources) for MEI conversion after the score player merges. He downloads the 1888 Peters orchestral scan (IMSLP #912194) himself.

**Why:** The score finding (2026-11-20-public-domain-scores.md) asked; IMSLP bars automated downloads.


## 2026-11-20

**Decision:** Operator agreed all six forward-secrecy recommendations (dm-forward-secrecy.md, "Decided"): backup locked by phrase + password (six suggested words), backup asked once preselected, the website runs the Rust implementation as WebAssembly, block list restored from the phrase, contacts' new devices listed not announced (own always announced), timers start on read. Then: "Pause so I can game." All seven in-flight agents asked to stop at a step boundary, commit, write a handoff and end their turn; resume each by SendMessage when he says resume. Merged and pushed before the pause: v0.1565.0 (delivered), OpenMoji emoji, forward-secrecy design, score finding, squash-aware clean-worktrees.

**Why:** His decisions on his design questions; his PC is his while he games.


## 2026-11-20

**Decision:** Operator resumed after gaming and answered five questions: (1) sharp 0.34.5 to 0.35.5 "Yes." (done, 9de7ba691; byte-identical outputs on every call the scripts make; npm audit 0). (2) Content policy "Yes." to committing both servers to the six-step process, building hide-and-keep, and the rules-page truth pass; the NCMEC espteam email is his to send (the content agent drafts it). He added: "Makes sense to build the system in. We just want to make sure the system itself can't be abused." So hide-and-keep is specified as: hide reversible; kept copy sealed to the owner's key card (refused, said on screen, if none); no view button for anyone; export only, logged; deleted at one year, legal hold with its own end date; every action a signed moderation-log entry; never reaches sealed DMs; whether to tell the poster researched, not guessed. (3) Wallet old-address notice: "No point in worrying about the old address stuff since no one is using the app." Removed (no-backcompat rule). (4) ALLOWED_ORIGINS stops defaulting to another server: "Yes." (b322 agent). (5) OpenMoji credit line in the web reaction picker: "Yes." (emoji agent). BUG-322 code fix merged 5a788f29a after verify-relay on main (first run's exit code was tail's, rerun with the real one: 0 failures, both new tests ran).

**Why:** Operator decisions recorded at once; the abuse requirements are his words turned into testable guarantees.


## 2026-11-20

**Decision:** Overnight (operator asleep, 'you have the PC'): the whole wave merged after gates on main: emoji credit (ea67c4df2), Linux tooling (e20391f71, then 1b74b5633 fixing tooling-linux's 12 first-run failures), content policy (60ee83b1d), wallet own label (b4bab9a7e; CLAUDE.md's Cryptography line updated), CSP (a1377bf55), BUG-329 ALLOWED_ORIGINS (0b2123102), score player rung 1 (d26fdda70), PQ conformance (aaedc4d85), DPG evidence (4602a268c), desktop emoji rungs 1 and 3 (59d28ae19). Live server work on united-humanity.us: the new CSP header applied (script-src 'self' alone, img-src keeps https:, api.github.com dropped as nothing calls it), verified from outside and in the browser with zero violations on six pages; FOUND sites-enabled/humanity was a separate, newer regular file and sites-available/humanity a stale copy (my first edit went to the stale one and changed nothing live; restored it exactly), then made sites-enabled a symlink to sites-available holding the live content, as provision-vps.sh lays it out (backups in /root: nginx-humanity.bak-2026-11-20-csp, nginx-humanity-enabled.bak-2026-11-20-csp and -postcsp). Live vs repo nginx differ only in order of upload blocks and per-server server_tokens (already off server-wide). ALLOWED_ORIGINS set explicitly on united-humanity.us before BUG-329 deployed (backup /root/relay.env.bak-2026-11-20-origins, relay restarted, healthy). Rust pin moved to 1.100.0 after the wave (SOP: before the next release's checks). In flight: hide-and-keep rungs 1-5, the DXC DLL licence finding. Queued: a third-party notices file generated from the local cargo registry (MIT/BSD notices must ship with the binary; found by the desktop-emoji agent), safe-markup.js's call language from a denylist to an allowlist of roots (review of the CSP merge), the wave's critic review. For the operator: resvg download (12 crates, ~909 KiB) for desktop emoji pictures; the DPG form's seven questions; hide-and-keep rung 6 (tell the poster?); whether to send the NCMEC email draft; a project-wide code of conduct (DPG 9c); score player questions (repeat at end; favourites).

**Why:** The operator authorised overnight work ("you have the PC"); recorded at once so a crash or compaction loses nothing, including the nginx layout trap.


## 2026-11-20

**Decision:** Overnight, second half. Merged after gates on main: Rust 1.100.0 (7b63eb0d6; verify 0 warnings, 6410 lib tests); DPG doc stale claims fixed (e38d80f9b); DXC finding (fb229b5cc: NEGATIVE, the bin SDK copies of dxcompiler.dll/dxil.dll are not on the SDK's REDIST list, the listed copies carry end-user/indemnity terms; build unchanged, the operator chooses the source; recommended DXC's own GitHub release pinned by SHA-256 with its NCSA licence beside, one download to approve); Linux CI rounds 2 and 3 (Verify fully green incl. tooling-linux from 78d0cd0fa); hide and keep rungs 1-4 (0117c15a3; CLAUDE.md move line names data/held/); third-party notices (a8b2d35f6: 746 crates, Settings > Credits; no GPL-family deps; MPL symphonia OK under AGPL as Secondary License; compiled-in egui fonts aggregate question open, gnu.org 429); BUG-331 safe-markup script gadget closed (61a0741de; the critic proved injected data-on-* ran code incl. key-backup exfiltration via a voice room name; now handlers run only if the page recorded or registered them; verified LIVE: injected markup ignored, calculator works); score player rung 2 + Fur Elise, Mountain King, Beethoven 5/i (6e0e2fd27); sim runner increment 5 (88adc3498: storeys headless 8 s vs 1m55 windowed, identical verdicts). RELEASE HELD: tagging would re-ship the SDK DLLs; all checks can run, the tag waits for the operator's DXC choice. Advisories CI red on RUSTSEC-2026-0459 (bundled SQLite via libsqlite3-sys 0.32/rusqlite 0.34, medium 6.8, fix needs a rusqlite bump = download for the operator to approve). In flight: hide-and-keep rung 5 (finishing gates; renumbering its owner-as-admin bug past 331), the non-repeatable routine soak trace. Operator questions accumulated: DXC source; rusqlite bump; resvg download; owner-role claim mechanism (hide and keep refused on live servers until an owner exists); rung 6 tell the poster; NCMEC email; code of conduct (DPG 9c); DPG form questions; symphony playback tempos; score repeat/favourites; settings 'My Devices' dead flag; market seller-profile dead markup; egui fonts aggregate.

**Why:** Recorded at once; the release hold and its reason must survive a compaction.


## 2026-11-20

**Decision:** Operator answers (midday): YES to the three downloads (the DXC release zip, the rusqlite upgrade ~5 MB, resvg ~909 KB), YES to the owner claim code, AGREED rung 6 = tell the poster nothing beyond the ban message, DPG answers 3/4/6/7 as recommended, submit 'maybe today or this weekend'. The DXC zip (SHA-256 matched GitHub's digest) carries LICENSE-MS.txt titled for the whole compiler beside the NCSA licence with no file mapping, so the orchestrator moved from option A to C: .github/workflows/build-dxc.yml (77af88015) builds dxc/dxcompiler/dxildll from DXC's NCSA source once per version into the asset release assets-dxc-<tag>; run 44815010319 started; build-desktop.yml switches to it (SHA-256 pinned, LICENSE.TXT beside each DLL, the licence test's PENDING emptied) before the next release, which carries the whole day's batch. CODE_OF_CONDUCT.md (0396e1bcd) applies the /rules wording to GitHub and Discord (the operator asked whether it differs from /rules; it adds no rules). DPG doc records his answers; advice on 1 (publish 'Shaostoul and the HumanityOS contributors', legal name only in the private submitter fields) and 2 (nearest individual/community choice, based in the United States). Agents dispatched: rusqlite upgrade (wk-sqlite), desktop emoji via resvg (wk-resvg; it found one more crate, float-cmp 0.9.0, 10 KB, asked of the operator), owner claim + handover + protection + the BUG-332 sweep (wk-owner; a named successor NOT built, asked of the operator).

**Why:** Downloads are per-file approvals; a licence that names the whole product travels in the zip, so shipping it would rest on reading Microsoft's NuGet table over the licence in the file itself. Building from source needs no reading. One release tonight instead of two keeps the day's release budget.


## 2026-11-20

**Decision:** Operator approved the named successor for hide and keep ("Might as well, just in case.") and the float-cmp 0.9.0 download (10 KB) for resvg. The successor went to the owner agent: the owner names one, admins see who it is, each held copy is sealed to both key cards, re-seal on change, no powers until the successor becomes owner. The resvg agent resumed with the yes. The DXC source build (run 44815010319, 20 min) published assets-dxc-v1.9.2609; build-desktop.yml ships it pinned by SHA-256 with LICENSE.TXT beside each DLL (9756fe63d); the licence test's PENDING is empty. Release still HELD on one runtime proof: booting the app with our built pair, which needs the 8.2 MB zip on the PC (asked, not yet answered).

**Why:** Without a successor the evidence in held copies dies with the owner; the relay's owner-only grants keep the second key from widening access while the owner lives.


## 2026-11-20

**Decision:** Server security notices the operator forwarded (Namecheap: nginx HTTP/2 and PHP; DreamHost: kernel CVE-2026-98432, IPv4 TCP). united-humanity.us (203.161.61.222, Debian 12): no PHP; nginx 1.22.1-9+deb12u11 (bookworm-security, 19 Nov, backports upstream 1.30.7 incl. CVE-2026-123633/-123007 HTTP/2) was installed by unattended-upgrades at 06:23 and nginx restarted onto it then, so HTTP/2 stays on; rebooted 13:20 into kernel 6.1.0-56 (linux 6.1.192-2, changelog names CVE-2026-98432), back in 30 s, same services, nothing failed, site/chat/relay API/git answer, federation reconnected. public.guide (Debian 13): already on kernel 6.12.117 (changelog names CVE-2026-98432) since yesterday; 43 pending updates (glibc, perl, python, sqlite, gnupg, tzdata) applied with configs kept, rebooted 13:22, back in 20 s, same services. Both servers 0 security updates waiting (check-server-upkeep). public.guide's relay is the v0.1565 binary (no deploy updates it; hide and keep reaches it at the next release).

**Why:** The operator sent both notices; package updates and reboots onto Debian's security kernels are the safe server work the standing permission covers, verified from outside after each.


## 2026-11-20

**Decision:** v0.1566.0 released and delivered (7e8b29298): the operator approved downloading our own DXC zip (8.2 MB) for the runtime proof; verify-runtime 3/3, panics 0, the game reported DXC with our built pair and built the clouds; lints, rig-tests 1979, test-lib 6463, verify-browser-webrtc all pass. The tag's desktop build fetched assets-dxc-v1.9.2609, its SHA-256 check passed, every platform built; the operator's root pair is now our build (archive-build copied it). Then merged the SQLite upgrade (a30fbdf1d, BUG-334: rusqlite 0.43, SQLite 3.54.1, our own r2d2 adapter since r2d2_sqlite lags; tokio-stream removed, gltf native-only): verify-relay 3724/0 on main, deployed, the live relay healthy, and the Advisories workflow GREEN for the first time since RUSTSEC-2026-0459. euclid: the operator said remove it if unused; it is never compiled (no path in the native tree) but Cargo fetches it on every build through kurbo's weak feature, so deleting it would not stick; asked whether to keep it or drop resvg. Open: rustix 1.1.6 (one small crate, clears an unsound notice) needs his yes; the owner agent (claim, handover, successor, protection, BUG-332 sweep) still running; the resvg agent waits on the euclid answer.

**Why:** Release only after proving our own compiler build boots the game; merge the SQLite upgrade after the tag so the release stayed exactly the checked tree.


## 2026-11-20

**Decision:** Operator, on the phone app: keep euclid ("Less work for us."); rustix 1.1.6 downloaded and landed (2dda25930); Android Keystore "We should add that."; staying connected while closed "Whichever one you believe is best" -> the orchestrator chose a foreground service with a visible notification first (no extra app, no third party), UnifiedPush later; he will prepare community testers for the Play Store's 12-tester rule and look for F-Droid's inclusion policy himself; he asked how to run just android-signing-key (told: PowerShell in C:Humanity; it asks for a backup passphrase twice). Dispatched wk-androidA (pages-only start on phones, redraw-on-change, the download page's Android steps) and wk-androidB (Android Keystore via JNI with jni 0.22.4 already on disk; opt-in foreground service, javac+d8 in build-apk.sh; may push its OWN branch to run build-android.yml by workflow_dispatch, never main). DPG form advice given (public email publishes the name: suggested a role alias; raw logo URL; sectors and solution types).

**Why:** The phone work was approved direction since 2026-11-14 ("I'd like to try it on my phone"); no local Android toolchain and no approved download for one, so the Android agent verifies on GitHub's runners through its own branch.


## 2026-11-20

**Decision:** DPG application: the operator filled in every page of the DPGA form with the prepared answers (updated today for the code of conduct, the DXC build, outside-code notices; organisation type Other; sectors and solution types chosen; ADA-type laws deliberately not claimed) and SAVED it, NOT submitted: "We'll wait until we finish current important work. If the Android/mobile version lands before we submit we'll update the form to include it." Fields to revisit before submitting are listed at the top of docs/outreach/dpg-application.md (9b owner-claim sentence; mobile app in solution type and indicator 4). Also merged desktop emoji pictures (20d829f45); the new APK signing key works (run 44843607630 signed with the project's key); dispatched wk-emojihalo (dark-theme outline and gradual precache: the operator's rule, saved as memory feedback_gradual_background_work).

**Why:** An application under review cannot be edited, so it waits for the owner claim code and the phone app.


## 2026-11-20

**Decision:** Owner branch NOT merged: the critic found 3 HIGH (the export grant is a bearer token every admin sees, and parts are sealed to the successor too, so a successor reads held copies while the owner holds the role; the website's re-seal trusts the relay's recipient list, the desktop's check_ready never ported; a link-code redeem overwrites the owner row) plus 4 MEDIUM and 3 LOW. All ten went to a fix agent (wk-ownerfix) on top of the branch; a second critic pass gates the merge. Also: the operator asked for a Music page v2 (whole-song piano roll with a length slider, condensed wide layout, a searchable infinite written-music catalogue with sources, plainer Explore, a Like-a-seed button, a 2D orchestra stage plot with instruments and mics for future in-game orchestras with NPCs/players, broadcasting real orchestras in real venues; "What else could we do?"). Dispatched wk-musicui: the whole plan in docs/design/music-page.md (with the orchestrator's additions: always-visible Now playing strip, Solo and meters, genre/mood cards with audition, pieces-heard history, MEI/MIDI export, shortcuts, MIDI input as a later rung needing a download) plus a dated broadcast-rights finding, then rung 1 built.

**Why:** Security findings are work now (2026-10-09 rule) and a gate added to one mirror must exist in both; the music asks are approved direction, planned whole and built in rungs.


## 2026-11-20

**Decision:** Merged: emoji outline + gradual precache (e897845b2), phone pages-only start + redraw-on-change + download-page APK steps (df764b7b9; verify-runtime 3/3 on main). Android key store branch HELD: its critic found lock-screen text shown by default (VISIBILITY_PRIVATE is a request), Remember->Quick PIN leaving the seed (desktop too), device-transfer not excluded at targetSdk 35, PIN wording; fix agent wk-andBfix running. Owner fixes: server+desktop done, the website half continues in wk-ownerfix2 (signed part requests, two-phase acceptance on the web, /claim interception); operator AGREED the 60-minute acceptance window. Operator asked to start the DESKTOP pages-first too and build the world gradually ("draw it out over several seconds to get people in chat faster"): wk-pagesfirst dispatched (per-frame budget, Play finishes the remainder with words, a three-way setting). He asked for a Frontier-Elite-II-like way to play any piece in MIDI: sent to the music plan agent as play-in-a-style (styles as data: retro FM, GM-like, orchestral, piano, chiptune), SMF import (own reader vs crates compared, no download), free-MIDI sources and their rights, optional scene cues.

**Why:** Security gates both mirrors; gradual background work is his standing rule; the music wish belongs in the one music-page plan.


## 2026-11-20

**Decision:** Operator: the desktop's world build DEFAULTS to "only when I press Play" ("That way we can test non-game stuff faster"); background and at-start stay as choices (sent to wk-pagesfirst). Music answers: midly 0.5.3 download YES (40 KB, Unlicense, rayon optional and already locked); first sound styles retro FM and solo piano; pieces-heard history across restarts with Clear; a card's Listen plays 20 s then returns; first ensemble string quartet then the full orchestra for the Fifth. Merged Music page v2 rung 1 (a3f2673c3) and dispatched rung 2 (wk-music2: mixer strips with Solo and meters, audition, history on disk, seek in written pieces, MEI/MIDI export, MIDI import through midly, shortcuts); rung 3 (styles + stage plot) follows. Android key store leftovers (wk-andBfix2) running after a second critic pass; the owner fixes' website half (wk-ownerfix2) running; the day's second release waits for both so the APK and the in-app owner claim ship together.

**Why:** Recorded at once per the persistence rule.


## 2026-11-20

**Decision:** QUEUED after music rung 2 lands (same crate, so not in parallel): (1) SEEKABLE composition: each section/bar gets a seed derived from the piece's seed so any point can be computed directly (instant 'how the piece looks X minutes out', instant seek, players in one place hear the same music from seed + start time); (2) a LONG-ARC planner: the composer plans the whole piece's shape first (theme statement, build, a planned climax, key change, return, coda, instruments entering and leaving over the whole) from per-genre arc data, then fills the notes, so 10+ minute pieces have real structure instead of one pass of the form then improvising. The operator asked (2026-11-20) whether the same seed gives the same notes at 1, 60 minutes or days on any device (yes, same version, without the adaptive layers), whether a new song is just a new seed (yes), and whether that helps more complex songs (yes: this). Also answered: Android full keyboard input needs Java (Android's IME is a Java API); recommended our own ~150-line text-input view compiled by build-apk.sh's javac+d8 step, not Google's GameActivity library.

**Why:** Determinism makes the whole piece knowable, which is what long-range musical structure needs.


## 2026-11-20

**Decision:** MERGED Android rungs A1 (key store) + A4 (stay connected) as 88d1ee459, after two critic rounds (wk-andBfix, wk-andBfix2), every finding fixed with a red-first test; Android CI green (run 44872153404). Key store file is now 68 bytes (two alternating sealing keys per entry, the unlocked-only rule bit kept for Settings' words). Took the agent's three recommendations as my call: (1) a leftover start-up cannot forget shows in Settings only, no launch pop-up; (2) start-up looks at the unused slots every launch (on Linux a locked keyring holding a leftover may ask to unlock; only when something asked-to-be-forgotten is still there); (3) a failed delete of the OLD key after a successful re-remember is logged only, retried by the next remember or forget.

**Why:** Owner and Android were the two pieces the day's second release waits for; owner is next (second critic review once its verify-relay finishes).


## 2026-11-20

**Decision:** Owner branch worktree-agent-a0011f73c859a80e7 finished (website half of findings 1/5/6, BUG-337..346, three gates that had never run fixed; just verify, verify-relay exit 0, KATs, held fixtures both ways, web 36/36). SECOND REVIEW dispatched as two critics with separate lenses: relay/Rust (claim, handover, acceptance, role writes, signed caller) and website/JS twins (malicious relay, byte-for-byte twin agreement, /claim paths, tests that cannot fail). Not merged until both report and every HIGH/MEDIUM is fixed. BUG numbers 335 (Android, merged) and 336..346 on the branch: renumber if main moves.

**Why:** The operator's requirement: 'We just want to make sure the system itself can't be abused.' Security branches get a critic before merging.


## 2026-11-20

**Decision:** Owner branch SECOND REVIEW: not merged. Both critics agree nobody takes the owner role without the code or the owner key and earlier findings 1,3,4,7-10 are fixed at root, but the two-phase re-seal is structurally weak: the acceptance digest is computable from plaintext hashes without opening anything (owner-alone garbage swap on successor removal), the recipient check is an unlogged read of every copy by a non-owner, change grants let the owner read without an export, every change hands the relay the restore keys (whole manifest), and the recipient identity is the relay's word (a compromised relay lists its own key as "Bea"). MY CALL: held seal v4, a change RE-WRAPS part keys and never re-encrypts bodies (header key commitment; pieces bind the commitment not the slot list; the relay keeps bodies byte for byte and checks the commitment; recipients check only their own slot; no restore keys move; acceptance over the staged header hashes + round id), plus fingerprint/pinned-key recipient choice, rollback/carry-out exclusion, held-caller domain line, /claim near misses, reload/socket, owner-key link redeem refused, bounded ClaimMisses. Brief wk-ownerfix3.txt. ALSO a LIVE bug on main found by the web critic: signed requests sign purpose+ts exactly like chat messages, so posting the chat line account_export hands the room a 5-minute replayable credential for POST /api/account/export; brief wk-sigreq.txt (domain line + one-time nonce for every non-chat signed request). The second release today goes WITHOUT the owner work (APK + whatever lands from pagesfirst/music2); owner ships after a third review.

**Why:** Envelope encryption (re-wrap the data key) is the standard design for changing recipients; it removes the content exposure the check created instead of patching around it. The operator: We just want to make sure the system itself cannot be abused.


## 2026-11-20

**Decision:** Operator at bedtime: "We have been doing a lot of nongame dev stuff. What game dev wise do we need to work on?" Answered from the docs with a ranked game list: (1) the arrival and first hour as one playable path (game-setting-and-intro.md, mostly answered 2026-11-03/11, nothing built) together with (2) the survival quest chains (quest-chains.md, designed 2026-10-30, nothing built); (3) activities and creatures (activities.md, decided 2026-11-14: fishing, foraging, hunting and butchering, then combat with PvP arenas first; creatures need a spawner); (4) skills rung 3 on; (5) multiplayer past two people (trade escrow needs server-held inventories); (6) the headless sim runner increment 5 on. DISPATCHED tonight: quest chains rung 1 (wk-quests1.txt: P1 joins, P2 several-quest HUD line, P3 intake ledger, and every chain row that needs only those; teaching figures sourced and refutation-checked). The arrival intro waits for the desktop press-Play start to merge (both touch world entry).

**Why:** The systems exist; what is missing is the layer that teaches them and gives the first hour a shape (the 2026-09-19 playable assessment and the 2026-10-04 first-hour audit said the same).


## 2026-11-21

**Decision:** Merged Music page v2 rung 2 (2e0024397; BUG-336 drums in no part; midly std-only, absent from the relay) and the desktop pages-first start (e10efd0ae; default only-when-I-press-Play per the operator, 914 ms to first page frame vs 8,814 ms; verify-runtime 3/3 and verify-phone-start 6/6 on the branch; the combined tree checked native+relay+lints). Took both agents' recommendations as my calls: Music: overview click seeks AND moves the window with Follow off; imported MIDI on piano until the styles (now rung 3a, dispatched with swing/intensity/A=432/440 folded in); meters on the dry sound. Pages-first: a build Play waits for stays at normal priority (below-normal starved it to 121 s beside compiles); the remaining 262/529 ms page-frame gaps under the background build and the Play card get a profiling follow-up. Also noted: lib-tests logged a deterministic failure (every_placeholder_is_double_braced) as FLAKY passed_alone, worth a toolsmith look. Owner branch round 3 renumbers its BUGs after main's 336.

**Why:** Batch ready for the release: Android APK, pages-first, emoji pictures, phone start, Music rungs 1 and 2.


## 2026-11-21

**Decision:** v0.1567.0 RELEASED and delivered (c9edc0226): pages-first desktop start with world on Play, Android A1 key store + A4 stay connected, Music v2 rungs 1+2, desktop emoji pictures + outline, phone pages-only start, SQLite 3.54.1 and rustix advisories. Release exe checks: verify-runtime 3/3 panics 0; verify-phone-start PASS (pages ready 1,036 ms vs 10,451 ms old order; world ready after Play 9,247 ms; frame share worst 0.04 ms of 2 ms); lints; rig-tests; test-lib 6,544 passed. check-delivery OK. Noted for the profiling follow-up: a 3,050 ms gap between page frames before Play on the busy machine (may be redraw-on-change idling). Owner work NOT in it (third round running).

**Why:** First release of 2026-11-21 (the second of the batch day); the APK attaches through the Android workflow on the tag.


## 2026-11-21

**Decision:** Owner round 3 (re-wrap, seal v4) HANDED OFF part-way (worktree-agent-af967ed3d82c36c37 at 6cfc91605): D1-D8 built on relay+desktop, website code built, owner-chat-web test not reworked, full gates not run; BUGs renumbered 337-348 (earlier rounds) and 349-359 (this round). My answers to its three questions: fingerprint confirmation takes the LAST TWO groups (32 bits; one 16-bit group is ~65k relay tries); a checking recipient learning each part key from its own slot is an accepted, written residual; TOFU-pinned key cards count as trusted, stated. Continuation dispatched (wk-ownerfix4.txt), then a third critic review before merge. Also: v0.1567.0 APK attached to the release and mirrored on united-humanity.us (/releases/v0.1567.0/), so the phone app is publicly downloadable; DPG form fields 9b + mobile get replacement text once the owner claim lands.

**Why:** The operator: We just want to make sure the system itself cannot be abused.


## 2026-11-21

**Decision:** Quest chains rung 1 HANDED OFF (worktree-agent-a283cad9ba579b146): seven survival quests (Water First, Food First, A Night's Sleep, Clean Hands, Ready for Accidents, Keep It, When Water Leaves You) finish in a 30-day soak on the real systems; P1 joins (after: AnyOf/AllOf), P2 tracked quest, P3 intake ledger, plus E1 Drink/E2 Keep/E3 Learn; a refutation pass fixed 10 taught claims; found and fixed energy draining during sleep (numbered 337 on its branch, will renumber). My calls on its questions: keep E1-E3; a normal 16-hour waking day must end ABOVE the fatigue line (today it lands exactly on 25), from a sourced drain, both modes, no nap instruction; quest rewards that do not fit the pack go to home storage with words. Continuation dispatched (wk-quests1b.txt): the tower planting that sowed nothing in the soak, the unseen reds, gates. The quest agent's security flag (Modify Shared Resources) checked: main clean, no stash, no push, no edits outside its worktree; the flagged step was likely git add -A inside its own worktree.

**Why:** Game work the operator asked about at bedtime; correctness checks before merge.


## 2026-11-21

**Decision:** Merged the lib-tests flaky misfiling fix (0724539e8, with the WRONG message: my chain's grep for '# pass' failed so the heredoc never wrote the message file and git commit read a stale file of the same name; corrected by an empty commit 7c86ee9ec carrying the real message, no force push; lesson in memory dev_workflow_tooling). The policy suite on main passed 17/17 in four of five runs; one run under compile load failed one timing case: a follow-up. Signed-request fix (worktree-agent-a64ca819c035be099) reported done with every gate green: request bytes now 'hum/request/v1' + purpose + timestamp, one relay check (5 min back, 30 s ahead, one-time nonce per route), every route and caller moved, chat lines starting with a hum/... domain line refused; its BUG entry is 337 (owner branch holds 337-359 unmerged and renumbers at its merge; quests numbers from 360). A critic reviews it before merging.

**Why:** Security branch: review before merge.


## 2026-11-21

**Decision:** Merged Music rung 3a (94dfa2fec): sound styles as data (retro FM own FM voice, solo piano reduction by rule, by-instrument-number for imported MIDI with missing programs named), swing, intensity, A=432/440 on the page; block budget gate per style. Took its recommendations: per-piece loudness waits for the rung-5 meter; empty GM programs stay named on a stand-in. Follow-up found: the Written music tab overflows at phone width (rung 1's search row): fold into the next Music agent (rung 3b stage plot). SIGNED REQUESTS NOT MERGED: the critic confirmed chat/request separation but found two PRE-EXISTING HIGHs on main: (1) request signatures name no server, so any relay replays what a person sends it at another relay (the desktop's background federated history reads hand a malicious server signed reads of another server's restricted rooms with no user action); (2) the identify handshake names no server, so a malicious server can relay another server's challenge and become the person there (slash commands such as /link run on socket identity). Plus MEDIUM: key case variants get fresh nonce slots; the nonce store grows unbounded via request-supplied tags; LOW: purposes not naming targets, restart forgets nonces, profile_v1 outside hum/ domains, reused cache-bust versions. MY CALL: every signature a person's key makes for a server names that server as the address the app opened (WebAuthn-style relying-party binding), checked against the relay's public names; canonical key form; bounded nonce store with fixed tags; purposes name targets incl. body hash; refuse pre-restart timestamps (no persisted state); delete admin_federation. Brief wk-sigreq2.txt, continuing the same branch.

**Why:** Security is work now; the operator: We must protect the users.


## 2026-11-21

**Decision:** Owner round 3 FINISHED on worktree-agent-a08d7e86d0295601d (two-group fingerprint confirmation, website owner test rewritten for the re-wrap with the round-2 critic demos A-D as tests seen passing the abuse on the old code first, the handoff's unrun reds all run, v3 fixtures deleted, re-seal names renamed re-wrap, snapshots looked at; just verify 6,611 lib tests, verify-relay exit 0, KATs, held fixtures both ways, web 85/85; BUG 337-359 on the branch). THIRD REVIEW dispatched as two critics (server/core; website/desktop client with a malicious relay). Merge order to settle the BUG numbers: whichever of owner and signed-requests round 2 lands first keeps its numbers, the other renumbers. Follow-up for after both merge: the held caller signature (hum/held-caller/v1) should move onto the request scheme with its audience line; until the signed-requests branch lands, main does not refuse chat lines that begin with a hum/ domain line.

**Why:** Third design round; the operator wants the system unabusable.


## 2026-11-21

**Decision:** Owner THIRD REVIEW: server side found nothing HIGH (no admin reaches owner-only effects, no early successor powers); website side found one HIGH: both apps pin EVERY good card in any pushed key_cards frame (and anyone who ever DMed), so my 2026-11-21 call that a first-use pin counts as trusted was WRONG (a relay pushes its own card R, lists it as Bea, R is picked untyped and decrypts every part; demos critic3-web A1/A2). RETRACTED that call. New calls (wk-ownerfix5.txt): trusted = only an explicit fingerprint confirmation or a friendship pass, never a pin; apps take only cards they asked for; the confirmation asks for two fingerprint groups at RANDOM positions chosen fresh each time (32 bits typed but a grinder must match all 96; the fixed last-two-groups was grindable in about an hour on a rented machine); picker names sanitised to [A-Za-z0-9_-]{1,24}, fingerprint in its own field; a building mark plus a carry-out recheck of every recorded acceptance digest (a two-socket owner could swap headers after the successor checked); hides during a pending change seal their copy after the change settles, never rolling it back; restore.plan synced; claim code file 0600; thread-reply /claim guard; Restore/Export compare the opened manifest with the item clicked; successor removal stated as not a cryptographic revocation. A fourth, targeted review follows.

**Why:** The operator: We just want to make sure the system itself cannot be abused. A wrong call of mine is corrected on the record.


## 2026-11-21

**Decision:** Merged survival quest chains rung 1 (f3b8b2b90): eight survival quests, P1 joins, P2 tracked quest, P3 intake ledger, E1-E3, rewards to home storage when the pack is full, the Energy fixes renumbered BUG-360 to BUG-337 at merge (main's next number; pending branches renumber from main's end at their merges). Its questions: the radish cup (2.4-8.2 g against a 300 g item, about 1.6% of harvests yield anything) -> MY CALL: a harvest keeps its fractional yield toward the next item, never falsifying data (wk-harvestfrac.txt, domain-writer dispatched); the midnight-start first day of 22.5 hours awake -> nothing unless the operator sees it in play. Its rule slip noted: it rendered an offscreen snapshot while another HumanityOS.exe was running. NEXT GAME RUNGS dispatched: the arrival rungs 1 (Library pages The Fleet, Coming back as yourself, What is made up; glossary) and 2 (respawner pods, General Services, wake_at, the death screen's list) per game-setting-and-intro.md section 9 (wk-arrive1.txt).

**Why:** Game work the operator asked for, in the design's own order.


## 2026-11-21

**Decision:** Merged the page-frame gaps fix (706def65c, renumbered BUG-338 at merge): before-Play worst 3,050.6 ms to 41.3 ms (a settings save and the instrument list's first read on the frame), the Play card 606.8 ms (939 on one run) to 127 ms (build threads off the frame's core; the star sky's GPU memory held behind a compiles' gate because wgpu-hal 24 DX12 creates every buffer and texture under one allocator mutex shared with the frame's uploads), world ready after Play 10.2 s to 9.0 s; new judge rules incl. no page frame over 300 ms after the last while building. Batch since v0.1567.0 for today's second release: Music rung 3a, survival quests rung 1, the page-gaps fix, the lib-tests misfiling fix; waiting on Music composer (mus4b), harvest fractions, arrival rungs 1-2, and the owner (round 4) and signed requests (round 2) security branches, each with a review before merge.

**Why:** Release batching.


## 2026-11-21

**Decision:** Owner round 4 (worktree-agent-ab7d7d30fa889852e) handed off with all twelve third-review findings fixed and each test seen red: pin only asked-for cards, trusted = confirmed fingerprint (memory only) or friendship pass, two random-position groups, honest-name rule with separate name/fingerprint fields, the building mark and the carry-out recheck of every acceptance, hides during a change wait in data/held/.waiting-<id>/ and seal after it ends, restore.plan synced, claim code 0600, thread-reply /claim guard, answers counted only on the relay's acknowledgement, Export/Restore compare the manifest. BUGs renumbered 338-372 after main took 337 (main has since taken 338 too: renumber at merge). Its gates (just verify, relay check, verify-relay, snapshots) are running in its background script ownfix5-gates.sh. Took both its recommendations: the confirmed mark stays memory-only (re-confirm after a restart); a waiting hide's plaintext stays unsealed out of every view until the change ends (at most about 90 minutes). FOURTH review (one critic, both lenses, round-4 diff) dispatched before merge.

**Why:** The operator: We just want to make sure the system itself cannot be abused.


## 2026-11-21

**Decision:** Owner FOURTH review: S1, S3's lock order, W3, W5, S4-S7 hold; two MEDIUMs: (1) the 'friend given a pass' trust exemption is relay-steerable (one Follow back click on a relay-listed 'Bea' makes R a pass-holding friend, so no groups are asked); (2) any connected server can crash the desktop app with one key_cards frame: a byte slice of the raw key panics on a multi-byte character (key_cards.rs, on main too at :269). Plus: website nameSuccessor skips the name rule; waiting hides can leak (crash before the note, replace path never seals, reports-clear, doc false, duplicates); the grind cost was overstated (1-2 us per candidate, so three ground groups pass one ask in five); a test that cannot reach the under-lock recheck; W7 binds the report not the item. MY CALLS (wk-ownerfix6.txt): NO trust exemption at all, every handover and naming asks FOUR fingerprint groups at random positions (64 bits a grinder must match); waiting hides: note first, seal whenever a change ends incl. replace, a cap on the wait, reports kept, idempotent sealing, the doc's guarantee 2 exception stated; W7 compares author and time too. The byte-slicing class across ~20 sites (several remote-reachable: DM pass failures, contact requests, key cards) goes to its own agent on main with a char-safe helper and a lint (wk-safeprefix.txt). Round 4's gate run was stopped with its agent (round 5 re-runs the gates).

**Why:** The operator: We just want to make sure the system itself cannot be abused; a remote crash is a security defect, so it is fixed on main at once.


## 2026-11-21

**Decision:** Signed requests round 2 FINISHED (worktree-agent-ad13a876aa80297c4): requests signed hum/request/v2 + audience (the host the app opened) + purpose + time, sign-in hum/identify/v2 + audience + nonce + key, the relay checking against its own names (PUBLIC_HOSTS, ALLOWED_ORIGINS, TURN_PUBLIC_HOST; loopback only when bound to loopback) via the Host header; lowercase-only keys; a bounded 200,000-entry replay memory with static tags; purposes name their targets incl. body hashes; pre-start requests refused; profile copies in hum/profile/v1; admin_federation deleted; a script-version table refusing reuse. BUGs 339 (round 1) and 340. Gates: verify in pieces, verify-relay exit 0, KATs, web tests, verify-second-player 2/2, verify-copresence 22/22. Pre-merge server check done: both servers name their hosts (united-humanity.us: ALLOWED_ORIGINS https://united-humanity.us,https://chat.united-humanity.us, TURN_PUBLIC_HOST; public.guide likewise) and both nginx configs pass proxy_set_header Host $host on /ws and /api/. A critic reviews round 2 before merge. Its question (a Public address field on the Relays page's Host-a-node section, setting PUBLIC_HOSTS): MY CALL yes, per the GUI-first rule, as a follow-up right after merge.

**Why:** A relay that knows none of its names refuses every sign-in, so the live servers were checked before this can ship.


## 2026-11-21

**Decision:** Signed requests round 2 REVIEW: the core holds for unique names (no Host/case/port/bracket/trailing-dot/X-Forwarded-Host trick makes B accept A's signature); one MEDIUM: relays sharing a name (automatic loopback names on any loopback-bound relay, home nodes' loopback and LAN names that collide across households) accept each other's sign-ins and requests, and the sign-in audience is not tied to the websocket's Host; LOWs: the desktop's audience_of reads backslash URLs differently from ureq's url crate, refusal words list every name (links onion to clearnet), $host drops a non-default port behind nginx and PUBLIC_HOSTS is undocumented, the start-time refusal vs clocks (unit not After=time-sync.target), media_suggest and agent_override unbound, passes take their audience from the server-supplied DID (older), the version table lacks history. Neither live server is exposed (unique names, no onion). MY CALLS (wk-sigreq3.txt): sign-in audience must equal the upgrade Host; no automatic shared names (loopback only behind a dev/test switch, private addresses only from private peers); the desktop computes the audience with url::Url; refusals never list own names; nginx templates keep the port, PUBLIC_HOSTS documented and written by the setup scripts; units wait for time sync; the two purposes name targets; passes name the address the app opened; the version table backfilled and rising; the Public address field on the Relays page in this round (GUI-first).

**Why:** Security is work now.


## 2026-11-21

**Decision:** Owner round 5 (worktree-agent-a4216023926a3f7fb) handed off: no trust exemption (every handover and naming asks four random fingerprint groups, drawn afresh, never the same set twice running), the arithmetic corrected (1-2 us per candidate; three ground groups pass no ask; four ground groups, about 2^64 candidates, pass one ask in 15: ACCEPTED as the written residual), key_cards.rs cut by characters, the website's successor name check, the waiting-hide gaps (note first and synced, replace path rolls back and seals, a 100-minute cap, reports kept, package = hide id for idempotence), a test reaching the under-lock recheck, Export/Restore compare author and time too. Web reds seen; Rust reds and the full gates not run; branch BUGs renumbered 339-373 plus 374-380 for this round (final renumber at its last merge). Continuation dispatched (wk-ownerfix7.txt), then a fifth review. Note: a cargo started by an agent keeps running after TaskStop and holds that worktree's build lock.

**Why:** Security work continues until a review comes back clean.


## 2026-11-21

**Decision:** Merged the harvest basket (93949c834, BUG-339): a harvest's fraction of an item is kept per player per item and counted toward the next whole item; harvest_quantity's rounding removed; CropPicking::carry removed; saved with the world. Took its recommendations: the kept grams are weightless and not edible (bookkeeping under one item each); the Garden panel's crop card gets one line of what is kept ('112 g of 300 g kept') as a small GUI follow-up. Main now ends at BUG-339; pending branches (signed requests 339/340 and later, owner 339-380) renumber from main's end at their merges.

**Why:** Never falsify data; let every gram count.


## 2026-11-21

**Decision:** Merged the composer's seekable pieces and long arc (233712b18; eight engine music tests that could never pass fixed, the phone roll's letters, the Written search row) and the text-cut fix (bbb5ad530, BUG-340: humanity_core::text, every counted string cut moved, tests/text_cut_lint.rs; remote-reachable crashes closed on the desktop and the relay, e.g. the first 200 bytes of any malformed message on the relay). Combined trees checked native + relay + lints before each commit. Starting today's second release (v0.1568) with: lib-tests fix, Music rung 3a, survival quests, page-frame gaps, harvest basket, composer, text-cut. Not in it: arrival rungs 1-2 (running), owner round 5 (gates running, then a fifth review), signed requests round 3 (running). Pending BUG numbers renumber from main's end (340) at their merges.

**Why:** The batch includes remote-crash fixes; ship them.


## 2026-11-21

**Decision:** v0.1568.0 RELEASED and delivered (the second release of 2026-11-21): survival quests rung 1, the harvest basket, Music rung 3a and the composer's seekable long arc, the page-frame gap fixes, the text-cut crash fixes, the lib-tests misfiling fix. Checks on the release exe: verify-runtime 3/3 panics 0; verify-phone-start failed its new 300 ms rule once under heavy compile load (background: mirror_skills 504 ms; play_during: world_passes 440 ms) and PASSED on a re-run of those two boots (worst 280 ms, different stages): load, but the rule is borderline on a loaded machine; lints; rig-tests 2,024; test-lib passed with two flakes logged (a music timing budget; the harvest basket save test comparing f64 exactly across serde_json, whose default float parsing is not exactly round-trip: test fixed after tagging to a 1e-12 tolerance). Follow-up noted: frame_mirrors rebuilds all 90 skills' GUI rows every frame (gate it to frames that draw the Skills page or rebuild on change, like the Garden mirror).

**Why:** Release record.


## 2026-11-21

**Decision:** Signed requests round 3 (worktree-agent-aaf6115c932a599d2) built C1-C7, C9, C10: the sign-in audience must equal the websocket's Host (an Arrival passed from ws_handler); loopback names only behind HUMANITY_DEV_LOOPBACK_NAMES=1 and only from loopback clients; LAN names only from the same /24 (/64); audience_of via url::Url (url was already in Cargo.lock: no download; THIRD-PARTY-NOTICES regenerated to credit it in the relay build); refusals never list own names; nginx $http_host, PUBLIC_HOSTS documented and written by provision/tor scripts; the start time from the monotonic clock plus a clock-behind message and the relay unit waiting for time sync; media_suggest and agent_override name targets; the script-version table backfilled (399) and rising; the Public address field on Host a node. Not done: C8 (passes name their audience) and the two sign-in boot rigs. MY CALL on its question: a home node keeps its loopback names for its owner's own app, restricted to that computer by the peer rule. Continuation dispatched (wk-sigreq4.txt). Live-server work after merge (mine): deploy nginx $http_host (nginx -t, reload), check PUBLIC_HOSTS/ALLOWED_ORIGINS, the time-sync drop-in via server-files.txt, restart the relay.

**Why:** Security is work now.


## 2026-11-21

**Decision:** Owner round 5 FINISHED on worktree-agent-ad422c175b33954db (head 0c4f91f6d): every Rust red run and recorded (R-a to R-l, P-1, P-2), main's merged lints caught two byte cuts and a reuse_switch case (fixed), main's multibyte-key test could not reach its refusal on this branch (which drops unasked cards first) and was rewritten to ask first and seen red, BUGs renumbered to 341-382 (main holds 338-340); gates on the final tree: just verify (6,667 lib tests), the relay check, verify-relay exit 0, KATs, held fixtures both ways, web tests, snapshots looked at. FIFTH review dispatched with the builder's pointers (cap_waiting_at standing down during a stuck carry-out, identify_unnoted's file-name match, the /reports-clear live path, the fresh draw's parity, the merge resolutions). Also corrected wk-common.txt: toolchain 1.100.0, and the commit-message-file rule from today's slip.

**Why:** Merge only after a review comes back clean.


## 2026-11-21

**Decision:** Merged arrival rungs 1-2 (ad49eabad: the Library's The Game's Story shelf with three pages following the operator's recorded answers; respawn pods in each Homestead bedroom, Cabin Block A and the new General Services zone by the Medical Bay with ten bunks and a medbay; wake_at saved; the death screen 'Your body died. You did not.' with a wake list; the relay honours the wake place and writes a body ledger line; just verify-respawn) and the skills mirror + Garden basket line (54712675e, BUG-341: rows built only on frames that draw a reader, mirror_skills 0.140 to 0.013 ms with no page open; the main screen's Skills section now shows practice quality's words). OWNER FIFTH REVIEW found a HIGH in MY confirmation design: the typed fingerprint groups were copied from the owner's own screen, and no person could see their own fingerprint anywhere, so the check verified copying, not comparison (a relay listing its own key as Bea passed with no grinding). Redesign (wk-ownerfix8.txt): everyone sees their own fingerprint (Settings, the check prompt); the owner's screen names only POSITIONS, the person reads those groups from their own screen and the owner types what they hear; the listed key's groups never shown before a match; a mismatch warns plainly and blocks that key (no fresh draw); plus a drop guard for a stuck carry-out, identify_unnoted deleted, stale comments, sealing off the async threads. Lesson saved in memory feedback_checks_that_cannot_fail. Arrival's open operator questions, recorded with recommendations: the name 'field lifeline' (keep), where the fleet is now (between the stars once rung 7 passes), weapons and Hardcore (section 10 questions 4, 6-10), the Homestead pod in the bedroom (keep); rung 3 (Arrivals and the desk) needs his answers to question 10 (bedroom reading) and 12 (the gateway).

**Why:** Game rungs in the design's order; security until a review comes back clean.


## 2026-11-21

**Decision:** Signed requests round 4 (worktree-agent-a67c95c83ab108f02) built C8: friendship pass v3, file pass v2 and household permit v3 name the address the app opened (aud), never the server's did:hum; the relay's OwnNames::admit_pass checks aud against its own names plus the peer rule before any signature check; passes re-minted under new store keys; on its own home node the owner's app names the node's Public address, else its LAN address; KATs and fixtures regenerated; red test 'a pass made out at one server is refused at another that claims its identity'. Gates not run on the final tree (handed off). MY CALLS on its questions: (1) each release's bump-version.js stamps shell.js and settings-app.js without changing their ?v=, breaking the new script-version table: make bump-version.js itself give stamped scripts a fresh ?v= and record them (not a skill step that can be forgotten); (2) friends reaching one server by different names stay accepted. Continuation dispatched (wk-sigreq5.txt): full gates, the stamp fix, release build, second-player and copresence rigs, final BUG renumber. Then a targeted review of rounds 3-4 before merge, then the live-server changes (nginx $http_host on both servers, time-sync drop-in and systemd-time-wait-sync, relay restart).

**Why:** Security branch: review before merge.


## 2026-11-21

**Decision:** Signed requests rounds 3-4 REVIEW: C1, C3, C5, C7, C8, C9, C10 fixed; one HIGH: local-network reach (C2) used the edge-decided client address, so through any proxy on the node's own computer (Tor forwarding to 127.0.0.1, the onion the Public address hint suggests) a visitor counted as this computer, and an X-Real-IP the visitor writes was believed; loopback peers also satisfied LAN names; the round-2 pass-through attack returned for home nodes with an onion (a test asserted the forgery as admitted). LOWs: refusal words as a name-membership oracle; the start-time rule weakened by a backward clock step; passes on the owner's node revealing its LAN or first public name; 100.64/10 and .local too wide; systemd-time-wait-sync disabled on the live servers. MY CALLS (sent to the running finisher as added scope, wk-sigreq5-add.txt): reach from the RAW socket peer only, any proxied connection never local, loopback peers satisfy loopback names only, a node with a forwarded name lists no loopback names; one generic refusal for every audience/reach/port failure; a pre-restart signature never accepted whatever the clock does; passes name only the Public address; tighter CGNAT and .local reach. I enable systemd-time-wait-sync on the servers after merge.

**Why:** Security is work now.


## 2026-11-21

**Decision:** Operator report on v0.1568.0: 'I can't seem to play the procedural music any more. I can click play 20 seconds but, then it seems to switch back to the sheet music.' Cause read: settings.music.written persists once a written piece is chosen, and only Stop on that piece (Written tab) or Play again on a composed piece in the heard list clears it; genre and mood cards only change the genre and mood, and the 20-second audition returns to what was playing (the written piece). Workaround given: Written music tab > Stop on the playing piece. Fix dispatched (wk-musicback.txt): choosing composed music anywhere (a genre or mood card, a new seed, a favourite) switches to it, the strip gets a back-to-composed control, the Listen tab says which kind plays.

**Why:** An operator-reported defect in a shipped feature.


## 2026-11-21

**Decision:** Merged cooking rung 1 (b5241dfb1): heat, time and doneness by a model of the food's inside heating; safety by CDC/FDA figures (poultry 74 C, fish 63 C, eggs 71 C, beans 30 min at a full boil); Simplified (default), Guided and Realistic (thermometer needed) levels; unsafe dishes keep their risk, burnt ones are lost, overcooking costs vitamins via USDA retention factors; meal quality acted on; Cook It Through; the refutation pass refuted nothing and corrected eleven wordings (finding 2026-11-21-cooking-safety-facts). BUG-342 open (Fry Egg and Make Pancakes make bread). My call on its question 2: beans simmered below a full boil stay unsafe (cautious, labelled as the game's choice). Its question 1 is the operator's (game pacing): should a dish take its real cooking time on the game clock at 1x (rice about 24 minutes), able to burn if forgotten (recommended, rung 2)? Asked.

**Why:** Game work in the activities order.


## 2026-11-21

**Decision:** Merged the composed-music fix (3daf2b6ba, BUG-343): one rule back_to_composed called by genre and mood cards, seed/genre/mood changes, favourites, share codes and What plays' radios; the strip's Back to composed music; Listen names the kind playing. Snapshot snapshot_music_listen_written written but not rendered (a rig held the machine): render it and 'music' when clear. OPERATOR on cooking time: 'Does that mean if the gameplay was accelerated, like growing food, that cooking would be accelerated too? Not everyone wants to wait hours for a meal to cook. We have to some how justify cooking meals over a long period of time. Why would players want to spend hours cooking a meal.' My answer (recommendations, not his decision): a Cooking pace setting like growth speed (Quick default, a dish in about 10-30 s with the chosen heat and minutes still deciding doneness; Real time for those who want it), long cooking never blocking (start it and keep playing; only Realistic burns a forgotten pot, with a HUD reminder), the reason to cook slowly being payoff (quality and longer well-fed effects, one pot feeding the household or crew, keeping longer, skill), never required. OPERATOR on the Music page: 'I still think we need to work on the music page. The layout isn't quite right... Let's start with figuring out all of the elements we need... We need a playlist of music. We have the premade music and we have procedural music which are kind of the same but, different... Let's make sure we get this stuff figured out before we develop it too much more after the procedural music not playing.' So NO further Music development until the v3 design is settled. Proposed: one always-visible transport bar (previous, play/pause, next, seek with time, shuffle, repeat, volume, Like, Up next), a Who chooses switch, areas Now playing (with a collapsible Sound panel), Library (written + composed favourites + stations), Playlists (+ queue), History; items of three kinds (written piece, composed piece = genre+mood+seed+length, station = endless). Three questions to him: one mixed playlist (recommended), whether an I-choose queue carries into the world (recommended yes, danger breaks in), transport at the bottom (recommended).

**Why:** The operator wants the music design settled before more building.


## 2026-11-21

**Decision:** Owner round 6 FINISHED (worktree-agent-a2e01b155e9781116, head 0b433a396): everyone sees their own fingerprint (desktop Settings > Account, website Settings and the chat menu, the check prompt); the owner's picker shows positions only, the person reads those groups from their own device and the owner types what they hears; the listed key's fingerprint shown only after a match; positions drawn uniformly; judge_at Empty/Short/Matched/Mismatched; a mismatch warns, is logged and blocks the key for the session; tests type only what the other person's own screen shows (the fifth review's demo is a real test in three places); L1 drop guard plus catch_unwind and a per-pass minute; L2 identify_unnoted deleted; L4 sealing on blocking threads. BUGs 343-388 (main ends at 342). Gates: just verify (6,704 lib tests), the relay check, KATs, held fixtures, web tests, snapshots looked at; verify-relay exit 101 only on the music crate's load-sensitive audio-budget timing test (passes alone; also seen flaky in other agents' runs today: a follow-up to make those timing gates robust under load). MY CALL on its L2 question: an empty noteless folder (no file at all) may still be removed. SIXTH review dispatched.

**Why:** Merge after a clean review.


## 2026-11-21

**Decision:** Owner SIXTH review: the round-6 core holds (own fingerprint from the device's own key; positions never reach the relay; uniform draw; listed fingerprint only after a match). One HIGH: the relay can write a fake 'Your fingerprint is ... read them from here' into the app's own check prompt (unsigned check, unfiltered owner_name) or a system chat line, and withholding owner_state empties the chat menu's real fingerprint; the genuine prompt line arrived after the finish and only taught the fake's shape. MEDIUM: round 6's spawn_blocking await inside the hide is cancelled when the moderator's socket drops (broadcast, federation, signed record, report decision lost; SealingNow released early; seal_package captures the card before the held lock). LOWs: the mismatch block lost on a desktop server switch or new tab; words not excluding this server's own messages and calls; a panic inside the DB closure poisons Storage::conn. MY CALLS (wk-ownerfix9.txt): a person's own fingerprint ONLY in Settings > Account (and the website's chat menu, computed at startup), with words that a fingerprint in a chat line, message or prompt is never yours; prompts drawn only after their signed action verifies, names by the honest-name rule, no relay free text; system lines never in the app's voice; the whole hide one task owning SealingNow, sealing under the held lock; the block per server and key (desktop until restart, website localStorage 24 h); 'a call or message that does not go through this server'; a poison-recovering storage lock. Also: my earlier Music inventory was wrong on two points (the strip has Pause/Previous/Next; What plays is the who-chooses switch): corrected to the operator.

**Why:** Security until a review comes back clean; correct the record.


## 2026-11-21

**Decision:** OPERATOR DECISIONS, 2026-11-21 (verbatim): Music v3: one playlist mixing written pieces, composed pieces and stations, 'I think one list would be better.'; the I-choose queue carries into the 3D world, 'Yes. We still want danger music breaking in but, generally the music should be consistent regardless of which page we're on.'; the transport bar at the bottom, 'Bottom would probably be best for phone users and most consistent across all other media players like VLC.'; icons on the buttons, 'Let's add icons for the buttons too. Like play, fastword, etc.' Cooking pace: 'Yeah, I think quick is the better choice. Only hardcore players would want realistic.' (Quick default: a dish in about 10-30 s with the chosen heat and minutes still deciding doneness and safety; Real time for hardcore; goes into cooking rung 2 after preserving merges, since both touch the food systems.) MY CALL on the icons: drawn ourselves as vector shapes in theme colours (egui painter shapes; inline SVG we draw on the website): no icon licence, no download, no font glyph that renders as a box (icon_glyph_lint). Dispatched: Music v3 plan into docs/design/music-page.md, then rung 1 (the bottom transport bar with icons, the one mixed queue of written/composed/station items, the who-chooses choice holding everywhere).

**Why:** The operator settled the Music v3 design before more building, as he asked.


## 2026-11-21

**Decision:** OPERATOR, Music v3 layout, 2026-11-21, verbatim: 'What if we have the piano roll at the bottom like it is now, then just above that we have a row for that kind of music section. Then instead of having two sections that kind of show the same thing we move those volume bars in the mixer next to the actual kind of music section so we waste less vertical space on kind of similar elements?' Agreed and sent to the running v3 agent: from the bottom up, the transport bar, the piano roll, ONE parts row merging the visualizer's part bars and the Mixer (each part's live level bar and fader side by side, Mute and Solo under it, the spectrum at the row's right end; the separate Mixer section goes), then what plays in words and a compact Sound area (tuning, swing, intensity, style).

**Why:** The operator's layout for the Music page.


## 2026-11-21

**Decision:** Merged the arrival follow-ups (b8e44cddf): crew_seen by a shown/hidden picture difference inside each crew member's drawn box (passes in all three copresence orders); every shared floor, street, alley and corridor reads as a place by key; the one-person homestead's death screen says why it draws no General Services pod (its figures add up every machine in its file). Dispatched (wk-smallfix2.txt): Medbay/Barracks names by key, and the walker-first meet_figure_visible timing race. Asked the operator: should a household's figures count only its own machines (honest numbers, every home can draw the ship's pods, the family home's food figure drops because it now counts the Commons garden)? Recommended yes.

**Why:** Arrival rungs' follow-ups; one modeling question is the operator's.


## 2026-11-21

**Decision:** Preserving rung 1 HANDED OFF (worktree-agent-ab31088b34297af9b, f1d8c034b): drying (oven and sun, water content per NCHFP, Colorado State ranges), canning per the USDA 2015 tested tables shown in full for every jar size and altitude, a low-acid jar canned any other way marked BOTULISM RISK and never looking safe (a new serious illness, CDC words), dried and canned foods with their own USDA nutrition and long spoilage clocks, Simplified/Guided/Realistic levels, a Preserve quest objective, Dry It and Can It after Keep It; refutation pass 18 confirmed, 4 corrected for a dropped condition, none refuted (finding 2026-11-21-preserving-safety-facts). Not mergeable: the soak's person starves because canners and jars fill the 36-slot pack and the routine cannot put things away. Continuation dispatched (wk-preserve2.txt: a Store act, possibly the canner as a station item, the card's red run, gates). MY CALL: salting next rung as the country ham on the long-process clock with salt in grams. ASKED THE OPERATOR: botulism's game numbers (0.5 chance per bad jar, 7-day course, can kill a hurt body) or certainly fatal in Realistic? Recommended: in Realistic, fatal unless treated at a medbay; in Simplified, serious but survivable.

**Why:** Game work in the activities order; one stakes decision is the operator's.


## 2026-11-21

**Decision:** OPERATOR, 2026-11-21: 'Yes' to both recommendations: (1) botulism in Realistic is fatal unless treated at a medbay; in Simplified serious but survivable (sent to the preserving continuation as added scope); (2) a household's figures count only its own machines, the ship's machines shown as the ship's (dispatched, wk-household.txt: ownership per machine as data, household loops/meters/self-sufficiency excluding the ship's, the one-person homestead linking ship.ron with its colliding machine types renamed so it draws the ship's pods, honest Home page figures).

**Why:** Operator decisions.


## 2026-11-21

**Decision:** Signed requests round 5 FINISHED (worktree-agent-aa19c73fdc531d67a, ec35ab747): reach from the raw connection address at the edge (client_addr::direct_peer), any proxied connection never local, loopback = this computer only, a node with a Public address lists no loopback name, one refusal sentence for every audience/port/reach failure, the start time only ever raised, passes on the owner's node naming only its Public address, tighter CGNAT and .local reach, cryptography.md on friends by different names, and the release bump re-versioning stamped scripts (bump-version.js step 8, --changed-list, the release skill stages it). BUGs 344-347 (main ends at 343). Gates: just verify exit 0 (6,688), relay check, the relay battery, release build, verify-second-player, verify-copresence 22/22. MY CALLS on its three questions (safe by default): keep 'Only this computer' + Public address refused; keep no friend passes on a home node without a Public address; keep a LAN name through a proxy refused. A targeted review of round 5 dispatched before merge; then the live-server changes (nginx $http_host, the time-sync drop-in, systemd-time-wait-sync with a 90 s cap, relay restart).

**Why:** Security branch: review before merge.


## 2026-11-21

**Decision:** OPERATOR, 2026-11-21, verbatim: 'Let's make sure the first server we have setup, via united-humanity is the forgiving game mode. I think realistic will be too much for most people. Let's have the default player home be the fibonacci home that way each room has it's concerns isolated to itself. We can treat the bedroom as the battlestation/command center for one player. So, we can setup multiple TVs to cover all the game menu pages. Also, I think we had a mirror in the bedroom at one point. If a player runs in front of the mirror will it show the player's model?' Found: the realism levels (data/gameplay/levels.json) are each player's own choice today, most defaulting to forgiving; dispatched server-declared rules (wk-serverrules.txt: a relay ruleset with presets, Forgiving the default, played while joined, Settings showing the server's rules, set from Server Settings; united-humanity.us Forgiving). The bedroom's standing mirror is a wall screen showing the Profile page, not a reflection; dispatched a real planar-reflection mirror (wk-mirror.txt: a mirror surface type, a reflected-camera pass only when in view, the player's own body drawn in it in first person, a graphics setting Off/Low/High with costs, the Profile display moved to a screen beside it). ASKED which home becomes the default (the 55x89 Fibonacci-square homestead, today's default; the 21x34 Homestead for one, room program, one bedroom with a desk, recommended for 'one player'; or the 34x55 Homestead for a household) before building the command-center bedroom with TVs for every game page.

**Why:** Operator direction for the first server and the default home.


## 2026-11-21

**Decision:** Signed requests round 5 REVIEW: no HIGH; the Tor-to-loopback case fixed; MEDIUMs: a headerless forwarder connecting from a LAN address (Tor on a Pi or NAS, frp/ngrok/playit, Tor pointed at the PC's LAN address, Whonix) still makes visitors local because a node with a Public address still lists its LAN name; the owner is locked out of their own node with a Public address ('Add to my servers' saves the 127.0.0.1 URL it no longer answers to). LOWs: Tailscale route broken by the 100.64/10 rule; a public-name membership oracle through the signature step's words; a forward clock jump (even from a request's timestamp) locks out until restart; http origins add names; one test's asserts not pinning their rule. The live servers are unaffected (public names behind nginx). MY CALLS (wk-sigreq6.txt): a node with a Public address lists no LAN or loopback name unless the owner opts in (with words on the risk), docs say a forwarder must point at 127.0.0.1; the owner's own app reaches its node by a way it answers to (a loopback-only owner listener or the public name), tested end to end; Tailscale reach as an explicit opt-in; identical words for signature and audience failures on both paths; the start raised only by the relay's own monotonic-confirmed clock; https origins only. TIMING: merging changes sign-in, so the operator's v0.1568 desktop could not sign in to united-humanity.us until the next release, and two releases already went out on 2026-11-21 (the daily limit): planned to merge with tomorrow's first release; told the operator he can ask for tonight with a third release.

**Why:** Security until clean, without stranding the operator's own desktop client.


## 2026-11-21

**Decision:** Merged the room names and copresence race fix (68f7ec3ff: Medbay, Barracks and the cabin Washroom by key; a screenshot request can carry find so a capture reports where its own frame drew a text; verify-copresence passes in all three orders) and the music timing gates (453af8ec9: a yardstick timed beside every subject; no budget changed; load-proofed and slowdown-red; limits written). My call on smf2's question: the Commons' inner rooms get keys if they ever become detected rooms. Dispatched the lib-tests hang-report fix (a half-printed libtest line glued to the watchdog line made a rig test flaky under load).

**Why:** Merges and the next small tooling fix.


## 2026-11-21

**Decision:** OPERATOR, 2026-11-21, on the signed-requests merge timing: 'Why not just release it when website and desktop app both work? I don't mind doing a third release or more today.' So the daily limit of two releases is lifted for today. Plan: when signed requests round 6 reports, run a targeted review while building and testing the release on the merged tree locally (unpushed); if the review is clean, push the merge and the release together so the relay, the website and the desktop app update within minutes (archive the operator's exe at once); then the live-server changes (nginx Host $http_host on both servers with nginx -t and reload, the time-sync drop-in via the deploy plus systemd-time-wait-sync with a 90 s cap, relay restart) and an outside check of sign-in. A serious finding holds the push.

**Why:** The operator wants the server and app to change together, and allowed extra releases today.


## 2026-11-21

**Decision:** Owner round 7 FINISHED (worktree-agent-af56ae1d347892b87, fafcff7c6): a person's own fingerprint only in Settings > Account and the website's chat menu, from the device's own key at startup; check prompts drawn only after their signed action verifies against the owner the member list shows, held until the list arrives, honest names, no fingerprint; every relay system line drawn as 'From this server'; the whole hide one spawned task owning SealingNow, sealing under the held lock with the card read there; refused keys per server and key (desktop until restart, website 24 h localStorage); channel words; a poison-recovering writer lock. BUGs 344-394 (main ends at 343). Gates: lib tests 6,723 passed, verify-relay exit 0, KATs, held fixtures, web 754/754, snapshots looked at; just verify exit 1 only on the lib-tests-policy watchdog flake being fixed separately. SEVENTH review dispatched.

**Why:** Merge after a clean review.


## 2026-11-21

**Decision:** Owner SEVENTH review: HIGH: relay text still reaches the app's own voice (website: game-admin error frames, skill-verify request/response incl. a browser confirm(), friend-code frames accepted unasked; desktop: the app's voice is only a 'System' sender name, any chat frame or a member named 'System' is pixel-identical); MEDIUMs: the website's check prompt draws relay text through unsigned item ids (and declines the genuine change); structurally the website is served by the same server, so only the desktop app makes the comparison independent. LOWs: the held lock taken synchronously on the async runtime during a long seal; a shutdown mid-hide loses the signed record; duplicate held items for words-only posts; check_answer_ok wording. MY CALLS (wk-ownerfix10.txt): one app voice with a local-only origin no frame can set, drawn with a distinct mark; reserved display names refused at identify; every relay string server-marked, unasked friend codes dropped; ids coerced, no relay text in prompts; OWNER CHANGES ONLY IN THE DESKTOP APP (begin, check, accept), the website explaining why, a documented dual-UI parity exception; spawn_blocking for destroy and expiry sweeps; graceful shutdown waiting for in-flight hides; idempotent hides per report; honest words.

**Why:** The operator: We just want to make sure the system itself cannot be abused.


## 2026-11-21

**Decision:** OPERATOR, 2026-11-21: (1) default home: 'Yeah, for now we'll just default to the full fibonacci homestead.' That is already the default start (data/homes/starts.ron default: "homestead", the 55 x 89 m homestead), so nothing changes; the bedroom command center (one fixed wall screen per game page, the CONTROL ROOM rung already designed in docs/design/in-world-screens.md) goes into the homestead's upstairs Bedroom, dispatched after the mirror branch merges (both edit the bedroom). (2) release: 'Ideally we just finish everything we're working on and do a release so I can test what we're working on. I'd like to be able to do a proper test of the android app and claim owner for my desktop account.' So ONE release once the in-flight branches land: signed requests (round 6, then review), the owner branch (round 8, then an eighth review; it carries Claim ownership), Music v3, preserving, household figures, server rules, the mirror, the hang-report fix; the APK attached as before. After the deploy the relay mints a one-time claim code (its log and data/owner-claim-code.txt); the operator reads it himself on the server and pastes it into Server Settings > Overview > Claim ownership in the desktop app (I never read or relay the code).

**Why:** The operator wants one release to test the Android app and claim ownership of united-humanity.us for his desktop account.


## 2026-11-21

**Decision:** OPERATOR, 2026-11-21: 'We're at 85% usage, so let's make sure we finish all of those and then we'll pause to figure out what would best to work on next.' So NO new dispatches: finish the in-flight branches (signed requests round 6 + review, owner round 8 + an eighth review, Music v3, preserving, household figures, server rules, the mirror, the hang-report fix), cut the one release, deliver, then pause and plan with the operator. The bedroom control room brief (scratchpad wk-controlroom.txt: screen_walls, one fixed screen per in-world page in the upstairs Bedroom, a ship's status page, every page screen in view taking turns) is written and held for after the pause. Reviews stay targeted to the changed code to spend the remaining usage on finishing.

**Why:** The usage ceiling is near; the operator wants the in-flight work finished and released before choosing what comes next.


## 2026-11-21

**Decision:** MERGED Music page v3 rung 1 (df2edd22f: one queue of written pieces, composed pieces and a station; the transport bar at the bottom with drawn icons; Now playing = bar, piano roll, parts row; danger breaks in and a written piece resumes at its bar) and the browser-engine research (dc9d0523e: docs/reference/research/2026-11-21-browser-engines, findings/2026-11-21-widevine-licensing.md, a re-check addendum on the codec finding; recommendation: our reader + the platform web view (WebView2 / Android System WebView) + Servo as the engine we control, CEF in reserve, nothing toward DRM; first rung after the pause: a Servo host with GStreamer measured on a fixed site list). Music's four open questions went in as its recommended defaults (no compact bar in the 3D world; the station plays when Up next runs out; a composed piece lasts the 'A new piece' minutes; Previous always goes to the previous item). SIGNED REQUESTS round 6 reported (the owner's own door on 127.0.0.1 at port + 1 for the owner's key only; no LAN or loopback name beside a public one unless asked; Tailscale by the owner's word; one answer for a bad signature; no lockout from one clock reading; https origins only). Its targeted review confirmed all six fixes and found: MEDIUM-LOW Tor visitors sharing 127.0.0.1's identify limit can lock the owner out of the door; LOW a saved network node stops answering after the upgrade; LOW a slow boot clock can reopen a replay window; run_relay's door wiring untested; two vacuous checks. Round 7 sent to the same agent: limits keyed by door and address, the real start path tested, Add to my servers replaces the dead entry, the slow-boot rule or a documented residual with honest wording, the checks made real, then the full gate chain once.

**Why:** Finish the in-flight work for the one release; security findings are fixed now, not later.


## 2026-11-21

**Decision:** OPERATOR, 2026-11-21, on several browser engines chosen per service: 'Agreed. We want the fewest possible.' Recorded in docs/reference/research/2026-11-21-browser-engines/README.md (Several engines, chosen per service): an engine is added only when a service genuinely needs what no engine already offered can do. And on the round-6 review's Tor flood finding: 'We should fix this just in case. Sounds like a DDoS like issue.' Already round 7 item 1 (identify and edge limits keyed by door and address, the owner still signs in through his door while the main port's limit is exhausted).

**Why:** Each engine is its own security stream, wiring and set of sign-ins; protect the owner's own access to a node he hosts.


## 2026-11-21

**Decision:** MERGED the lib-tests hang-report fix (fc1c939fb): stdout and stderr read apart (scripts/lib/test-output.js), a watchdog line can no longer glue into a libtest line, a trailing half line names the running test only with one test thread. FOLLOW-UP for after the pause (not dispatched, usage): `just verify`'s 40-minute timeout covers the build as well as the tests, so on a contended day the build-slot queue alone can use it up and the message ('failed or ran past 40 minutes (a hung test...)') points at a hang that never happened (signed requests round 6 and the hang-report agent both hit it today): the wrapper should say the BUILD was still waiting for memory when cargo was killed before any test started. Also unaudited: other rigs that combine a child's stdout and stderr into one string before splitting lines.

**Why:** A check that misreports a queue as a hang wastes a round of investigation.


## 2026-11-22

**Decision:** SIGNED REQUESTS round 7 (229b086e3, main merged in as f0980b653 in worktree-agent-a8b8ba196716c41db): the owner's door keeps its own per-address counts (Tor visitors on 127.0.0.1 can no longer lock the owner out), run_relay's door path tested through serve_on with the owner key carried from the page's settings, Add to my servers replaces the dead loopback entry in place, Copy address never offers a network node's loopback port, two vacuous checks made real; the slow-boot replay recorded as a residual needing control of the server's clock (the simple rule let any stranger keep a wrong reading), with honest wording in cryptography.md. On the merged tree: relay check exit 0 (warnings 0), verify-relay exit 0, test-lib audience 30 and host_node 24 passed. HELD unmerged for the one release with the owner branch: the release's gates (verify, test-lib, release build, verify-runtime, verify-second-player, verify-copresence) run once on the combined tree. BUGs: the branch carries 344-349; the owner branch also numbered from 344, so whichever merges second renumbers.

**Why:** Ship the server, website and desktop changes together, gated once.


## 2026-11-22

**Decision:** MERGED household figures (4d1c91578, BUG-344 keeps its number; the signed-requests and owner branches renumber after it): a household's figures count its own machines only, the ship's machines (the Commons, the pods) are the ship's, the static meter 21.8 kWh a day, the one-person homestead draws General Services' pod, the Water and Air words re-measured 2026-11-21 with each figure's source; a fleet-level view of the ship's machines left for the fleet ledger page. PRIVACY FLAG raised to the operator (not changed without his word, it has been on main since 2026-07-01): data/self_sufficiency/location.ron scores the homestead for 'Silverdale, WA (Kitsap County ...) -- the operator's own region', and both home files' Energy notes quote that town.

**Why:** The household's numbers must be its own; the operator's location is his to publish or not.


## 2026-11-22

**Decision:** MERGED the mirror (a876d4ff2: planar reflection by Kooima's generalized perspective, the player's whole body in first person, Off/Low/High with High the default; CPU draw submission ~2.8 ms at High measured under load is over the 2 ms target: GPU-driven draws or room culling is the next rung; the Profile page moved to profile_screen_1 beside the mirror; window views in the mirror are black until the sky is drawn into it) and server rules (7e6149d64: GameplayRules presets Forgiving (default) / Realistic / Custom in data/gameplay/presets.json, stored in server_settings by guarded ALTER, sent in game_welcome and announced as game_rules, every system reads the effective level, Settings greys ruled rows while joined, Server Settings > ADMIN > Gameplay rules mirrored on the web). united-humanity.us needs no step: a live database takes gameplay_preset 'forgiving' on the first start (check after deploy with sqlite3 SELECT gameplay_preset, gameplay_levels FROM server_settings -> forgiving|{}). Their open questions went in as recommended: Realistic does not set the fleet to Stocked (presets are levels only); Custom has no 'player's choice' level until there is a need; the mirror's walnut box frame stays until a model.

**Why:** The operator wants the first public server forgiving, and the mirror real.


## 2026-11-22

**Decision:** OPERATOR, 2026-11-22: (1) on proof-of-work for newcomers under attack (the Tor onion-service style defense; known members skip it): 'Sounds like a worthwhile addition. Small addition, big impact.' Planned with role-based allowances (a small shared pre-sign-in allowance per address, per-key allowances by role after sign-in, capacity reserved for known members) as one security item after the release. (2) Funding: a paid server for subscribers, separate from 'verified' (which stays trust, never money), is to be seriously considered as the player count grows, beside supporter recognition and donations that visibly pay for capacity ('Okay, so we're on the same track'; 'We need to seriously consider it'). Research dispatched (Sonnet, docs only): docs/reference/research/2026-11-22-project-funding (donation platforms and fiscal sponsors, grants, the paid-server legal and platform side incl. Google Play billing) and a dated finding; anything personal stays out of the repo.

**Why:** Keep the servers and the maintainer sustainable as players arrive, without money ever buying access to the free server.


## 2026-11-22

**Decision:** OPERATOR, 2026-11-22: 'Can we update the values live? So people can see what current funding is at least via other things not my second job?' (Patreon, CashApp and GitHub Sponsors are live; Patreon brings about $20 a month.) Dispatched (Sonnet): the server's funding record grows per-channel monthly amounts and costs with as-of dates, served in /api/server-info, shown on the Donate page in both apps ('Donations cover $20 of $X a month'), edited by the owner and admins in Server Settings; automatic GitHub Sponsors / Patreon figures with tokens the owner stores are the rung after. The live server's figures are entered by the operator in the app after the release. Also settled: the homestead's reference location in data/self_sufficiency/location.ron stays as it is (the operator's own published choice). The funding research's FUTO note is from our records (the microgrant email of 2026-08-02); FUTO never replied, even to the operator's follow-up.

**Why:** Show supporters what their help covers, kept current without a shell.


## 2026-11-22

**Decision:** OPERATOR, 2026-11-22, on DMs without the server: 'I like the idea of having multiple. The tor one is something we should consider for next week's reset.' Plan: several DM routes; the server route stays the default (addresses hidden, offline delivery); opt-in direct over Tor onion services first (no server, addresses hidden, both people online, Arti); then plain direct connections with a warning that the other person sees your address (codes by QR, any channel or the same Wi-Fi; never a third party's STUN); then local network or Bluetooth for no-internet. Compare Briar, Cwtch, SimpleX and Session first. Queued for the 2026-11-26 reset with proof of work, live funding rung 2, the DPG submission, the bedroom command center and the Servo spike.

**Why:** Messaging should survive the loss of any one server without giving up privacy by default.


## 2026-11-22

**Decision:** RELEASED v0.1569.0 (e45b7ba89, tagged, delivered: check-delivery OK; APK attached by Build Android App): the server owner (claim ownership in the app, held seal v4 to the owner and a named successor, owner changes desktop-only, the app's own voice marked), Music v3 rung 1, cooking rung 1, preserving rung 1 with botulism by mode and the medbay, the real mirror, server rules (united-humanity.us reads forgiving|{} live), household figures, the hang-report fix, the arrival follow-ups. Gates on the release tree: release build, relay check, lints, rig-tests, test-lib 6,788 passed, verify-relay, verify-runtime 3/3 panics 0, verify-browser-webrtc, verify-second-player, verify-copresence, verify-respawn. The live relay minted its owner claim code (data/owner-claim-code.txt, 0600); the operator reads it himself. SIGNED REQUESTS held out of this release: integrating it with the owner branch needed real work (round 2 deleted POST /api/admin/federation, which the owner sweep test called; the owner branch's signed calls used the old format); its agent integrated it (c23f59711..00539f94e: the held caller now signs hum/request/v2, closing the chat-line replay of a held caller); a review of round 7 plus the integration runs before it merges for the next release. The eighth owner review's findings (relay text still reaching the app's mark through admin_erase_done and the desktop 'not sent' line, addNotice's default, an edit frame rewriting an app row, a multi-post hide mislabelled at restart; both HIGH routes also on main before) go to round 9 as a structural default-deny app voice. CI FOUND RED since 2026-11-22T00:27Z on one Linux-only test (release-files: gen-data-manifest.js --paths-only exited before its pipe write finished, cutting the list at 64 KiB once the emoji pack grew it); fixed by returning instead of process.exit (release-files.js uses exitCode). RUSTSEC-2026-0592 (url 2.5.8, stack overflow in Url::origin on nested blob: URLs, fix >=2.5.9) flagged by the advisories job: asked the operator for the download.

**Why:** The operator wanted one release to test the Android app and claim ownership; signed requests follows once reviewed.


## 2026-11-22

**Decision:** RELEASED v0.1570.0 (fd1e0e742, delivered: check-delivery OK): signed requests (rounds 1-8, integrated with the owner branch, the review of round 7 and the integration found no HIGH; fixed on main before the release: the owner's door keeps its own edge entry in a full table (test red then green), the L4 test's keys on unused seeds, four docs no longer describe the deleted POST /api/admin/federation, cryptography.md's L2 sentence, a stale comment) and live funding figures (the owner enters them in Server Settings > ADMIN > Funding figures or the web chat's Game Admin window). Gates on the release tree: release build, relay check, lints, test-lib 6,859, verify-relay, verify-runtime 3/3, webrtc, second-player, copresence, respawn; rig-tests failed once on the chat page's generated meta block (the version bump re-stamped shell.js), regenerated with gen-page-meta.js, rig-tests 2,097 passed. SERVER WORK, both servers: nginx `proxy_set_header Host $http_host` (backups humanity.bak-20261122-hosthdr, nginx -t, reload; 11 and 9 lines); systemd-time-wait-sync enabled with a 90 s TimeoutStartSec drop-in; public.guide's follower run by hand (updated to v0.1570.0, installed the relay's time-sync drop-in). Both relays healthy; logs say 'Signatures are accepted for: united-humanity.us, chat.united-humanity.us' and 'public.guide, chat.public.guide'; no sign-in refusals. One federation profile copy refused on public.guide right after its update ('over the limits or the signature did not verify', none in the 3 days before): watch item. A grep for 'claim' printed both claim codes into the session; told the operator, not used; lesson saved. Owner round 9 (structural default-deny app voice, wk-ownerfix11.txt) dispatched. CI Verify green again after the pipe fix.

**Why:** Ship signed requests with the server changes it needs, and keep the release honest about what it does.


## 2026-11-22

**Decision:** MERGED owner round 9 (3b4ba414b): the app's own voice is default-deny on both apps (desktop AppVoice with private fields, network text only as Relayed through honest_name or a bounded server-marked quote, edits and deletes touching only network rows, on_frame split for a sweep; website appLine the only way to the mark, addSystemMessage/addNotice plain; sweeps over every frame type on both apps; a part-way multi-post hide keeps its report open with true words). The NINTH review confirmed the structure on both apps and found: MEDIUM round 9's person-name rule would refuse the existing bots 'Deploy Bot' and 'Disk Guard' (release posts and disk alerts, silently): FIXED before merge (bot names keep single spaces, plain ASCII, never reserved; test red on round 9's rule, green after); MEDIUM the partial-hide words are stored but not shown on open reports, and a later decision overwrites them; MEDIUM the desktop draws an unasked admin_erase_done receipt in Server Settings as an app alert (predates round 9); LOWs (the web erase ask's single slot, i18n keys not forced literal, lookalike quotation marks in Arg::Quote, M5 edge words, parity of the 'not sent' line, the in-game overlay's '?:' for app rows). Those are owner round 10, briefed (wk-ownerfix12.txt) for after the 2026-11-26 reset with a tenth review. Gates on main: just verify OK (KATs), verify-relay 3,934 passed. The website and relay parts go live with this push; the desktop part ships in the next release (two releases already today). Everything in flight is now finished: the session pauses for planning with the operator, as he asked at 85% usage.

**Why:** Close the class of leaks structurally instead of route by route; stop before the usage ceiling.


## 2026-11-22

**Decision:** OPERATOR, 2026-11-22: claimed ownership of united-humanity.us from the desktop app ('You are now this server's owner, and an admin. The claim code is burned.'; the server shows one owner and the code file deleted). Next he claims public.guide the same way (its code is waiting). Funding figures: 'Might as well include it' (the $200 AI development subscription listed as a cost); he will gather the exact domain and VPS figures himself. On the url advisory (RUSTSEC-2026-0592): 'Do it.' url 2.5.8 -> 2.5.9 and form_urlencoded 1.2.2 -> 1.2.3 (cargo update -p url --precise 2.5.9). His GitHub Sponsors page's CC0 wording was already changed by him.

**Why:** The operator's own decisions and the security update he approved.


## 2026-11-22

**Decision:** The url 2.5.9 update merged and pushed (RUSTSEC-2026-0592; the servers get it with this deploy, the apps with the next release). OPERATOR, first phone test of v0.1570.0: 'when I'm entering my 24 word recovery phrase to join on my phone I can't scroll low enough when the keyboard opens to see the text box'. Cause: NativeActivity does not shrink the surface for the soft keyboard (the manifest's adjustResize only changes the content rect) and nothing in our code reads the content rect or insets, so every text box low on a page sits under the keyboard. Dispatched wk-androidkb.txt: read the visible area (android-activity's content rect or JNI insets), give egui only the area above the keyboard, scroll the focused box into view, and show the typed recovery words numbered 1 to 24; headless test at 412 x 915 with a keyboard inset; the APK built. Asked the operator whether a third release today may carry it (an in-place update needs a project-signed APK, which only a tagged release attaches).

**Why:** The operator cannot restore his identity on his phone until this is fixed.


## 2026-11-22

**Decision:** OPERATOR, 2026-11-22, on a third release today for the phone keyboard fix: 'Yes, that's okay. It's a usability fix.' (He had worked around it meanwhile: landscape mode with the keyboard moved.) So when the keyboard fix passes review and its gates, cut v0.1571.0 today: the keyboard fix, owner round 9's app-side changes and url 2.5.9, with the project-signed APK so the phone updates in place.

**Why:** The operator allowed a third release today for a usability fix.


## 2026-11-22

**Decision:** INCIDENT, caused by the orchestrator: checking the owner role with `sqlite3 /opt/Humanity/data/relay.db "SELECT count(*) ..."` as root over ssh on both servers (about 23:40 UTC) removed relay.db-wal and relay.db-shm under the running relays when the tool closed; every write failed with 'disk I/O error' (~190 per server) until restarts; the operator's desktop line 'Huzzah! Mobile app test worked first try!' (16:01 Pacific) was refused and never stored (the app showed 'Not confirmed by the server yet', correctly). united-humanity.us healed when the url deploy restarted its relay at 00:06 UTC; public.guide: deleted log files saved from /proc, clean restart at 00:08 UTC. Verified on copies: integrity ok on both; public.guide's saved log replayed onto its pre-restart copy = 74 messages = the restarted database. Recovery copies deleted. Rule added to CLAUDE.md Known gotchas and docs/ai/storage.md (never point sqlite3 at a live relay.db; read through the relay or a copy); memory ops_ai_can_do_vps_work updated. Told the operator plainly.

**Why:** An outage I caused; the rule keeps every session and agent from repeating it.


## 2026-11-22

**Decision:** The operator now owns both servers from his desktop key: united-humanity.us (claimed about 23:3x UTC) and public.guide (the relay logged 'Owner claim' at 00:34:05 UTC on 2026-11-23; the code file is gone). Verified without opening either database (the code file's absence and the relay's log). Also merged and pushed: the presence line said once per change (handlers/presence.rs; the operator saw it three times over), and two guards against the sqlite3 deletion (the agents' tool guard refuses sqlite3 on a relay.db; every server installs scripts/vps/sqlite3-guard as /usr/local/bin/sqlite3, which opens the live database read-only). Next for the operator: the DPG form's 9b ownership sentence and the mobile fields after tonight's phone-fix release.

**Why:** Both public servers have an owner who can open what hide-and-keep holds; the guards keep the outage from recurring.


## 2026-11-22

**Decision:** RELEASED v0.1571.0 (the third today, the operator's 'Yes, that's okay. It's a usability fix.'): the phone app clear of the keyboard and Android's bars (VisibleArea.java reading the window insets through JNI, visible_area.rs shrinking egui's screen rect, keep_in_view), the recovery words numbered 1 to 24 with BIP39 misspellings in red, one secret field with a Show / Hide eye everywhere (web: secret-field.js on every password input), owner round 9's app side, url 2.5.9, the presence line once per change, and the website's privacy page saying when the server already had the choice (the presence fix would otherwise have left it on 'Telling this server...'). Gates: release build, relay check, lints, test-lib 6,876, verify-relay, verify-runtime 3/3, webrtc, second-player, copresence, respawn; rig-tests first failed on the third-party notices (regenerated for url 2.5.9) and on the privacy page's test (fixed with a 5 s wait and new words); after those, the release rebuilt from the final tree, lints and rig-tests 2,108 passed; check-delivery OK. Lesson: a release's checks must run after the notices are regenerated for any Cargo.lock change, and a relay behaviour change needs its web listeners checked.

**Why:** The operator's phone test found three usability blockers; this release removes them.


## 2026-11-23

**Decision:** OPERATOR, phone test of v0.1571.0 (2026-11-23): 'I can't upload images because the windows aren't scaling to the phone. Then the chat page UI needs work ... the go live and open studio buttons could be hidden in the studio page instead of also being in the chat page. Anything else stick out to you?' (The composer now sits above Android's buttons: the v0.1571.0 fix works.) Found: Attach browses the app's private folder (useless on Android's scoped storage) and its window overflows both edges; the rows above the messages take about 40% of the screen; 'More' twice; the profile picture over Switch; '?' clipped; the channel description under 'Copy link'; a narrow message box. Dispatched wk-phoneattach.txt (usage 97%, so one focused agent): Android's system document picker for Attach (ACTION_OPEN_DOCUMENT through a Java helper), every egui window fitting the visible area, Go Live / Open Studio moved to the Studio page, the overlaps fixed, and the full phone layout plan for the chat page written (built after the 2026-11-26 reset).

**Why:** Uploading pictures from the phone is a core use; the rest is the first cleanup the operator asked for.


## 2026-11-23

**Decision:** RELEASED v0.1572.0 (the first today): the phone attaches pictures and files through Android's system document picker (PickFiles.java, attach_android.rs), every window fits a phone (window_fit.rs, 20 windows), the Live strip off the Chat page in both apps, the room description and the bell and help clear of each other, the recovery words in as many columns as fit (BUG-409); the chat page's phone layout plan written in docs/design/chat-layout.md for after the reset. Gates: release build, relay check, lints, rig-tests, test-lib 6,890, verify-relay, verify-runtime 3/3, webrtc, second-player, copresence, respawn; check-delivery OK; the APK attached by Build Android App. Open: whether the Chat page should show an ON AIR line while streaming (decide in the phone layout pass).

**Why:** The operator's phone could not attach pictures; this release lets it.


## 2026-11-23

**Decision:** OPERATOR direction, 2026-11-23 (navigation, both apps): the main menu becomes a hamburger: a full-screen, scrollable, non-collapsible table of contents with big text (phones are small and people with bad eyesight will use it); the top bar is back/forward at the far left, then a 'Menu' button (hamburger + the word) with an animated RGB border, then a breadcrumb H icon > parent > child separated by a right arrow, right bullet or middle dot, the back/forward icons, the border and the separators sharing the animated RGB; a notification bell at the top right opening a full notifications page, plus a small popup of the most recent; tapping a notification goes to its page, and a chat notification opens the channel scrolled to the message with the conversation around it; the icon / text display toggle moves into the menu's last chapter as three radio buttons, and the breadcrumb follows it; the phone's '?' (desktop shortcuts like F1) is wrong on a phone; Chat on the phone should open the last channel or #global, not the rooms list; tapping the selected room must open it; the rooms list needs a way to close. Dispatched wk-phonenav.txt (Sonnet, usage 97%): Part A built now (chat opens a conversation, rooms list fixes, no desktop '?' on phones); Part B the full plan in docs/design/navigation-redesign.md, built after the 2026-11-26 reset.

**Why:** The operator's own direction for navigation on phones and desktop; the chat bugs block everyday use.


## 2026-11-24

**Decision:** OPERATOR, 2026-11-24, on the status check's note: 'Try accomplishing that with what usage we have.' Done (97d7e6de7): humanity-backup-db.service runs as User=humanity with UMask=0077, backups chmod 600 in a 700 folder, the deploy's replaced relay programs go to rollback/ (700, newest five) instead of backups/. Server work on united-humanity.us: 10 program copies moved to /opt/Humanity/rollback, every backup chowned to humanity and 600, backups/ 700, .gitkeep 600; a backup run by hand as humanity wrote a humanity-owned 600 file; the relay's owner-only warning went from 16 files to 0 after a restart. public.guide: existing backups chowned and 600 now; its unit switches with v0.1573.0 (its follower installs the release's copy). Status check before it: both servers healthy, 0 errors in 12 h, clocks synced and waiting at boot, backups every 30 minutes, the sqlite3 guard installed, the operator owns both. Also answered the navigation plan's six questions with recommendations (pending his word). v0.1573.0 is built and tested, waiting for the GPU (the operator is playing).

**Why:** Least privilege for the backup job and private backups, done within the remaining usage.


## 2026-11-24

**Decision:** OS check of both servers (the operator: 'How about the linux installs themselves ... All updated? Hardened fully? Anything else?'). united-humanity.us: Debian 12, kernel current, 0 updates, no reboot needed; public.guide: Debian 13. Both: SSH keys only (no passwords), fail2ban active, nftables default-drop inbound allowing only TCP 22/80/443 and UDP 3478 (the call forwarder), unattended security upgrades on (automatic reboot off), Let's Encrypt certificates valid to Dec 2026 / Jan 2027. DONE on public.guide: LLMNR and multicast DNS turned off (resolved.conf.d/humanity-no-llmnr.conf; it was listening, firewalled), 25 pending updates installed (apt upgrade, keeping configs), rebooted onto kernel 6.12.118 (back in about a minute; relay, nginx, fail2ban active; clock synced). Its 'debian' account (password locked, sudo) holds the same SSH key as root's first key, so it is the operator's own key. LEFT for the operator (recommendations given): automatic reboots for kernel security updates at a quiet hour (a policy choice); united-humanity.us to Debian 13 when convenient (Debian 12 is now the older release); the relay listens on all addresses at 3210 behind the firewall (binding it to 127.0.0.1 in .env would add a second layer).

**Why:** Keep both servers patched and hardened.


## 2026-11-24

**Decision:** RELEASED v0.1573.0 (the phone Chat opens a conversation, rooms open and close, no desktop '?' on phones, the music starts at a third); its first boot test ran in low impact beside the operator's game and failed only the forest's tree-card count (low impact turns most 3D trees off), the rerun at full graphics after the game closed passed 3/3. OPERATOR server decisions, 2026-11-24, all done: (1) 'Let's do it at 6AM Pacific time on both servers': humanity-reboot-if-needed.timer at 06:00 America/Los_Angeles reboots only when /run/reboot-required exists (4be6f6b70; enabled on both, next 14:00 UTC; ran once on each: no reboot needed). (2) 'Should we just remove it for safety?' (public.guide's cloud debian account): made unusable reversibly (expired, removed from sudo, its key and /etc/sudoers.d/90-cloud-init-users set aside; sudo -l: not allowed); full deletion waits for his yes. (3) 'Let's do it': BIND_ADDRESS=127.0.0.1 in both servers' .env (backed up as .env.bak-20261124-bind, never printed); both relays listen on 127.0.0.1:3210 only; nginx, the watchdog and the call forwarder (UDP 3478) verified; both sites answer 200 from outside. (4) 'We'll do the update after the reset. Ideally we keep everything updated and in sync. Especially in terms of security. We don't want weak links.': united-humanity.us to Debian 13 after the 2026-11-26 reset (memory and the reset list).

**Why:** The operator's own server policy: patched, alike, least exposed.


## 2026-11-24

**Decision:** OPERATOR, 2026-11-24: 'Do it. We find efficiency and security in removing superfluous things like that ... The goal is to "Keep It Stupid Simple" because, that's where the most efficiency and security comes from.' public.guide's cloud 'debian' account deleted (userdel -r; no process used it; the set-aside sudoers file removed; /etc/cloud/cloud.cfg.d/99-humanity-no-default-user.cfg stops cloud-init recreating it; root is the only login). The KISS rule added to CLAUDE.md Working norms and memory feedback_kiss_remove_superfluous; a KISS refactor pass is on the reset list. He also asked whether bots must show in chat and whether they could all be named 'System': answered (not 'System', a reserved name the app's own voice relies on; bots should be drawn as the server's own lines with a source label, kept out of the member list and every member action); waiting on his word to plan it.

**Why:** Simplicity is where efficiency and security come from.


## 2026-11-24

**Decision:** OPERATOR, 2026-11-24: (1) bots: 'Yeah, let's do that.' One voice (the server), small source labels, no member treatment; planned after the reset with the navigation redesign. (2) Direction, verbatim: 'what if we made a new channel called media. Instead of normal text channel it could be the files on the server. Then another channel called streamers. Kind of like a browser. Mouse over the video, start playing live as a preview at like 144p with audio. Click to go full screen and load the streamer's chat channel. That way the people stay on the chat page technically but, at that point I almost feel like chat needs to be renamed because, it's doing so much. Text chat, voice chat, video streaming, media sharing, then we have the servers. I feel like we need to rework the panels some how. I'm fairly happy with the main menu are on desktop and mobile. Though it still needs a bit tweaking we'll discuss later. The less pages our app has the better as it'll be easier for users to remember ... Even the music page could be moved to the channel location. So, channel isn't the right word either. I guess they're more subpages or......something.' So the Chat page becomes the hub where a server's sidebar lists kinds of spaces (text, voice, live streams with hover previews, the server's files, music), fewer top-level pages; a name for the page and for the items is open (recommended to him: 'Community' and 'spaces'); planned with the navigation redesign after the 2026-11-26 reset.

**Why:** Fewer pages are easier to remember; the chat page already does text, voice, streams, files and servers.


## 2026-11-24

**Decision:** OPERATOR, 2026-11-24: 'Let's do an assessment of all the pages a user can visit at the moment. See if any can't be found. We also need to think of how players could do some gameplay stuff in a non-3D game wise. Like tending to crops, equipment, or something else. We're trying to think of ways we can connect desktop and mobile with the same MMO server. I don't know how we could handle single-player stuff but, MMO makes sense.' Dispatched a read-only page audit (Sonnet; docs/design/page-audit-2026-11-24.md). Proposed to him (pending his word): one world on the server with the 3D world as one window and a phone/desktop homestead panel as another, on the same state; without 3D you do what your home's machines can do (the Automation engagement mode: watering schedules, harvest and carry orders for drones, crafting queues, status, market orders, skill plans, messages), while hands-on work needs the 3D world (goods stay physically carried); the server's real time (1x) makes checking in from a phone meaningful, with notifications that open the panel; the panel lives inside the game side, never mixed with the real-life pages (two realities); single player = your own private server on your own computer (Host a node already exists), which the phone joins like any server: one model, every world is a server.

**Why:** Desktop and phone share one MMO world; the design must keep the world fair and the two realities apart.


## 2026-11-24

**Decision:** Page audit merged (docs/design/page-audit-2026-11-24.md): 37 native pages, all reachable (navigation_tests.rs enforces it; Servers you run has only a tooltip-only way in); 48 web files, /music the one real web gap (reached only from Settings > Music); 7 menu rows useless on a phone (Characters, Studio, Testing, Dev Performance, Planet Tuner, Journal, AI); 14 web-only and 6 native-only pages; 8 near-duplicate groups; an unused placeholder.rs; the enum names Real and Homes not matching what people see. Recommended (for the navigation redesign after the reset): Market + Trade into one Market; Watch, Files and Studio into the Community hub; Servers you run + Server Settings into one Servers page; delete the Profile alias and placeholder.rs; one address for the Mission Dashboard; one name each for Quests/Onboarding, Browser/web/Bookmarks, Directory/Identity; the Library as the one reading home (Rules, Roadmap, Devlog as shelves); the Menu hides or explains desktop-only rows on a phone; about 37 to 32 desktop pages and 45 to 41 web pages. Open question to the operator: merge Tasks, Calendar and Notes into one Organiser page?

**Why:** Fewer pages are easier to remember, and every page must be findable.


## 2026-11-24

**Decision:** OPERATOR, 2026-11-24 (usage at 99%, so all queued for the 2026-11-26 reset): (1) 'Let's do this': remove placeholder.rs, the Profile alias variant, rename GuiPage::Real to Profile (Homes waits for Life vs Home). (2) 'Let's go with Market': Market and Trade become one Market page. (3) The Community left panel, verbatim: 'I like the idea of the left menu staying persistent. That let's us get rid of the sub menu buttons below the top menu. What are the other spaces we need to add in total? Also, let's say we press the server settings cog, instead of loading a fresh page, what if we replace the chat area and user list but, keep the left panel menu and top menu.' and 'At the top below the submenu we have a bar that shows the name of the server with the switch button on the right. I feel like that is redundant with the ability to select the server on the left panel.' So: a persistent left panel replaces the sub-row (Watch, Studio, Files, Organisations); the server bar with Switch goes; server settings open in the main area (left panel and top menu stay); proposed sections: You (notes to self, DMs, groups, organisations), Commons, each server with its spaces (text, voice, Live with Go live, Files, Music for listening together, settings by the cog), plus a Live-now list across servers. His screenshot also shows Deploy Bot, Disk Guard and Watchdog in the member list (the approved bots plan removes them). Open question to him: Tasks, Calendar and Notes into one Organiser page?

**Why:** One persistent navigation column, fewer pages, the main area shows whatever is chosen.


## 2026-11-25

**Decision:** OPERATOR, 2026-11-25, choosing the Community left panel: 'I'm leaning more towards the verb one. I feel like being intuitive for people brand new to tech would work out better.' So the persistent left panel is grouped by activity: TALK (DMs, groups, rooms, a server shown as a small tag), CALL (voice rooms), WATCH (live now), SHARE (shared files), LISTEN (listening rooms), ORGANISE (organisations), then Servers with each cog (settings open in the main area) and add; recommended on top: a 'For you' list that is the same list as the notifications bell (not yet confirmed by him); a long TALK list gets a server filter. Built after the 2026-11-26 reset with the navigation redesign.

**Why:** Plain verbs are the easiest words for people new to tech.


## 2026-11-27

**Decision:** OPERATOR, 2026-11-27, after the usage reset: 'I'm not set on the redesign. Let's work on other things other than the redesign.' So the navigation redesign, the Community left panel (verbs), the chat hub of spaces and the chat phone layout pass are ON HOLD (their plans stay in docs/design/navigation-redesign.md, chat-layout.md, page-audit-2026-11-24.md and the journal). Proposed plan for this week, security first: wave 1 (parallel, disjoint files) owner round 10 + a tenth review, proof of work and role allowances against floods, united-humanity.us to Debian 13, the leftovers cleanup and the Market merge, the DPG form's updated text, the phone app updating itself, the bedroom command center; wave 2 DM forward secrecy (the 2026-11-16 PQ decision), direct DMs over Tor (alternatives scan first), the KISS refactor pass, bots as the server's voice, live funding rung 2, the Servo browser test; smaller: the mirror's CPU cost, verify's timeout words. Waiting on his word before starting (he asked for the plan first).

**Why:** The operator wants other work than the redesign this week; security leads.


## 2026-11-27

**Decision:** OPERATOR, 2026-11-27, on the plan: 'We still want to work on the phone since we need it to be usable to have people test it for us.' So the chat phone layout pass is BACK IN (the navigation redesign, the verb left panel and the chat hub stay on hold; the phone pass leaves the top bar as it is). 'Let's go ahead plan it.' for play without the 3D world (docs/design/companion-play.md). On the Organiser: 'How do you propose combining it without just adding 3 tabs?' (answered with the one-kind-of-entry design: a note, given a checkbox, is a task; given a date, it is on the day; the page opens on Today and scrolls into the coming days; a project's board is a view of its tasks; waiting on his word). 'Let's proceed with wave 1.' Dispatched nine worktree agents (briefs in the session scratchpad, wk-common.txt THIS WAVE block lists their files): ownfix12 (owner round 10, a tenth review follows), pow (proof of work + role allowances, a critic before merge), tidy (placeholder, Profile alias, Real to Profile, Market + Trade merged by flow, not tabs), dpg (paste-ready form text), phoneupd (the phone app offers its own updates, checksum beside the APK), ctrl (bedroom command center), phonechat (chat phone layout), phonepath (every other page on a tester's path, both apps, iPhone testers use the website), companion (the plan). The orchestrator does united-humanity.us to Debian 13 itself.


## 2026-11-27

**Decision:** united-humanity.us upgraded in place from Debian 12.15 to 13.8 (operator, 2026-11-24: 'keep everything updated and in sync. Especially in terms of security. We don't want weak links.'), so both servers now run Debian 13 (kernel 6.12, glibc 2.41, git 2.47). How: backup first (/root/pre-trixie-20261127.tar.gz, root-only, 423 MB: /etc, /opt/Humanity/data without the live relay.db, Forgejo's database and config, /usr/local/bin; plus the encrypted relay database copy of 23:38 UTC); the upgrade ran detached under systemd-run (/root/hos-trixie.sh, log /root/trixie-upgrade.log) with confold so the server kept its own configs; 23:42 to 23:47 UTC; rebooted at 23:51; the relay waited for the clock and was back at 23:52:10, federation with public.guide relinked. Removed: the unused Ubuntu ansible package source (ansible was never installed; KISS). Changed: nginx.conf took Debian 13's base (TLS 1.2 and 1.3 only; the old base allowed 1.0 and 1.1; matches public.guide; old copy /root/nginx.conf.bookworm), and the initramfs RESUME pointed at a swap partition that does not exist (set to none; old copy /root/initramfs-resume.bookworm). Kept: the server's own sshd_config (GSSAPI and UseDNS off) and the provider's grub settings. Verified from outside: the site and git mirror answer, a TLS 1.1 client is refused, unattended upgrades follow trixie-security, fail2ban's three jails and the nftables rules are back. The deploy's glibc gate stays at Debian 12's 2.36, now framed as the oldest a self-hoster may run.


## 2026-11-27

**Decision:** Wave 1, phoneupd merged (e0ba5ac3c): the phone app offers its own updates. Same release feed and Look-for-updates setting as the desktop; offered only when a release carries the APK AND its .sha256; a line at the bottom of every page (Download, Not now), downloaded in the app, kept only on a checksum match, then handed to Android's installer through REQUEST_INSTALL_PACKAGES and our own read-only unexported provider (UpdateInstall.java; no AndroidX). Desktop pages show the same line. BUG-410 (phone was offered the Linux binary; Look-for-updates off did not stick; hourly check never fired on a phone). Not yet run on a phone: the operator installs the next release by hand once, then the release after it offers itself. Open question for him (asked once): keep the update line on desktop pages too (agent recommends yes). Same session: the Download page's 'phone app does not have yet' list dropped the key store and chat-while-closed (built 2026-11-20). Queued: a lexicographer pass after the wave for new words (checksum, and the pow/phone terms).


## 2026-11-27

**Decision:** PAUSED at the operator's request ('Let's pause so I can play games with my dad'): every build, test and agent of this session stopped so his PC is free. State to resume from: main has dd951d8fa (phonechat, the chat page's phone layout) COMMITTED LOCALLY, NOT PUSHED: native and relay cargo check passed on it; its filtered phone lib tests were cut off mid-run, rerun `just test-lib phone` and `just test-lib update_offer` then push. Finished and waiting to merge: tidy (worktree-agent-adf6109881e0b6aa4; Market+Trade merged by flow, Real renamed Profile, placeholder.rs deleted, BUG-411 website Market never signed in; its full lib suite was not rerun after its last small changes, so run test-lib after merging; overlaps phonechat in en.json, FEATURES.md, script-versions.json, frame_ui_run.rs, ui_snapshots.rs, icons.rs, web/chat/index.html, i18n-en.js) and ownfix12 (worktree-agent-a46e04c9c42b8c806; owner round 10; its critic was stopped mid-review, rerun it before merging). BUG-411 is claimed by BOTH tidy and ownfix12: renumber one to BUG-412 at merge. Stopped mid-work (resume by SendMessage to the agent, or a continuation agent from its worktree): pow (worktree-agent-a3639d4d6af218288, was in its final verify), ctrl / bedroom command center (worktree-agent-a8c17b9902b368c7c, final gates), phonepath continuation (final gates; phonepath's own worktree).


## 2026-11-28

**Decision:** Resumed after the pause. Merged and pushed: phonechat dd951d8fa (Chat on a phone: one header row, one More, the box on its own row; rows above the messages 257 -> 137 points), tidy 35f1d5260 (Market and Trade one page by flow, no Trades tab; GuiPage::Real renamed Profile, alias gone; placeholder.rs gone; BUG-411 the website Market never signed in), ctrl fe76d3851 (bedroom command center: two screen walls, nine live page screens, every page screen in view takes turns, out-of-view screens not framed, new Ship status page; BUG-412 verify-screens' inventory click fails on v0.1573.0 too, OPEN), phonepath e0611d688 + fix (every tester page fits a phone, touch helpers, small_button refused, warning strip wraps on an upright phone; BUG-413). Calls made (operator may overrule, stated once): trades tied to listings on the relay later as its own piece; port the website's Sell orders to the desktop Market next; pow defaults kept (member tier at 30 days, admins and owner change limits, 16-bit cap until timed on a low-end phone, signed HTTP by key next). Sent back for fixes after critics: pow (HIGH: reserve lane has no total cap and the capacity check runs before flood code, so ~100 addresses hold a 500-slot server; HIGH: unproven bot_ claims store 128 KB keys, ~6.5 GB; MEDIUM: known-key claims skip layer 1; MEDIUM: clients accept 32-bit puzzles that can spin forever) and ownfix12 round 2 (start-up recovery infers a cut-short run from held-set drift caused by Destroy/Restore/expiry and decides reports nobody finished; Rust voice lint bypassable via Arg aliases, impl blocks, ident macros: suggested a VoiceKey type guarantee; web lint misses bracket access). Lesson (critic): a per-address limit is only as strong as its least-checked entry point, and a test flooding from one address cannot prove a share is reserved. Both will be BUG-414+ at merge.


## 2026-11-28

**Decision:** Companion play: the operator answered all six questions (recorded in docs/design/companion-play.md section 12 with his words). 1 'Your home' under Play. 2 a PERPETUAL PLAY toggle for single player and servers ('Not everyone has the time to tend to things on that strict of a schedule'): the full rules while away become their own switch, a world setting in single player and a server setting on a server (one rule per shared world), starting off. 3 keep the Garden panel acting at any distance. 4 the Life page's game parts move to Your home once game and real life are separated elegantly ('The real/sim toggle was not the right choice'). 5 sealed notices to your own mailbox only, 'to see how it tests'. 6 admins cannot act on homes, but 'there may come a time where something breaks and they need an admin to fix it': a later rung designs an owner-agreed admin repair written to the signed moderation log. Rung 1 (read-only Your home page) is ready to build after the release. Also today: the phone app's silent self-update rung dispatched (Android 12+ PackageInstaller session with USER_ACTION_NOT_REQUIRED, UPDATE_PACKAGES_WITHOUT_USER_ACTION, default stays ask-me, a dated finding first).


## 2026-11-28

**Decision:** v0.1574.0 released (4e836c1b6, tagged and archived; check-delivery OK): the phone app's update offer, the chat page's phone layout, the phone tester path, one Market, the bedroom command center. Checks on the release exe: lib 6,928, rig 2,123, lints, relay build, verify-runtime 3/3 with no panics. The operator installs it on his phone by hand one last time; the next release offers itself. Operator answers the same day: phone auto-update DEFAULT ON ('I feel like auto-update should be default on to protect users.'), sent to the silent-update agent; the update line on desktop pages too ('Both.'); Ship status folds into Your home ('Sure.'); yes to Rust 1.100.1 and url 2.5.9; yes to deleting the old releases' Windows bundles. Deleting now: 2,381 assets (HumanityOS-windows-x64.zip and .tar.gz, 565 GB) on 1,191 releases v0.865.0 to v0.1565.0, the dist/HumanityOS/ bundles that carried the Windows SDK's dxcompiler.dll and dxil.dll; each release keeps its bare .exe (which loads the pair from beside it and never held it) and every other platform's files. The DPG form is ready to submit once that finishes and its indicator 3/4 line says so. He asked for a PC mockup of the Organiser (shown inline: one write box, a month strip, one scrolling column of days starting Today, undated notes at the bottom, projects open as boards) before deciding. After the release: glossary pass merged (96250d547), owner round 10 merged (e6c1ea127, BUG-414), both verifying before push.


## 2026-11-28

**Decision:** The DPG application is SUBMITTED: application GID0094643, 2026-11-29 02:29 UTC (2026-11-28 18:29 Pacific), status Under review (dashboard app.digitalpublicgoods.net/a/GID0094643). The review policy expects 4 to 8 weeks; watch for a 'Clarifications Required' notice (an unanswered one ends the application). docs/outreach/dpg-application.md now heads with that and its 'Paste these into the form' section is removed (the indicator sections hold the submitted text; Goal 4 says 'seven step-by-step how-tos' as pasted). The operator pasted the two answers from chat because the .md's blockquote '>' marks came along when copying: next time give paste-ready text in a code block with each paragraph on one line. Phone silent self-update branch: critic REFUTED parts around a sound core (receiver unexported with an explicit component, provider gone, version-bound check, no swap path): the app can be closed under the person who comes back during the install, an unfocused chat draft is lost; the default downloads the real 169 MB APK per release (about 1.35 GB in 8 days) on any network with no notice, docs said 'tens of megabytes'; the release check is remembered by version not file so Try again skips it; Stay connected stops after each self-update unannounced; Not now still installs; two downloads can race. Sent back: download by itself only on an unmetered network (Wi-Fi), fetch the manifest first, show the real size, re-check away before commit and after a delay, keep drafts, bind the check to the file's hash, restart Stay connected via ACTION_MY_PACKAGE_REPLACED. Lesson: check a feature's real download size before writing it into docs or weighing a default.


## 2026-11-28

**Decision:** Arm64 server merged (ce2bda6f8): releases build the headless relay for linux-x64 and linux-arm64 on GitHub's matching ubuntu-22.04 runners (free for public repos, glibc 2.35), with the relay lib tests run on each before publishing; the deploy picks the runner from the VPS's uname (first run: 'The VPS is x86_64/64: the relay is built on ubuntu-22.04', deploy green); provision-vps.sh and the follower pick by machine type and refuse 32-bit; SELF-HOSTING.md has measured requirements and a Raspberry Pi section. BUG-415 (security/privacy): provision-vps.sh used to install the operator's SSH keys as root's ONLY keys on every machine and default to the project's domain and the operator's mail; now no built-in identity, keys only when HUMANITY_SSH_KEYS names a file and only added, password login off only once root has a key. The operator's mail kept OUT of the repo (the per-server files ops/vps/node.env.<server> omit it; it lives in /opt/Humanity/node.env on each server); squash merge kept the intermediate commit that held it out of history. BUG-416: the relay .sha256 named a dist/ path. Servers: both node.env backed up as node.env.bak-2026-11-28 and brought in line (united-humanity.us from its per-server file plus the mail line; public.guide gained HUMANITY_SSH_KEYS); only provision-vps.sh reads node.env, so nothing restarted. build-desktop.yml dispatched by hand (run 46218226039) for the first arm64 relay build and the first Linux CI run of the relay battery. The operator approved all eight auto-update improvements ('I like the sound of all of these. Especially that smaller downloads.'): 1 smaller downloads, 2 resume, 5 a stop flag first (brief ready in the scratchpad as wk-update2.txt, dispatched after the silent-update branch merges), then charging-only, how often, What's new, own-server downloads, the desktop.


## 2026-11-28

**Decision:** The relay battery's first Linux CI runs (build-desktop dispatched by hand) found two cross-platform defects the Windows-only runs never could. (1) Fixed (646fba00a): the_storey_fields_move_no_shipped_file pinned ron pretty output taken with Windows' CRLF (ron 0.8.1's PrettyConfig::default() is \r\n on Windows, \n elsewhere); now explicit \n with the Linux values, passing on Windows too. (2) Open, agent dispatched: two farming golden tests give the same hash on Linux x64 and Linux arm64 (b0dde503...) but differ from the Windows-recorded golden (27d6b950...): the simulation's transcendental maths (exp, ln, powf, sin...) comes from each OS's libm (MSVC CRT vs glibc). Not a test problem: companion rungs 3a-5 run a home's simulation on a Linux host against a Windows client and need byte-identical results. The fix: one deterministic maths module over the pure-Rust libm crate (0.2.16, already in Cargo.lock, no download), a det_math lint for the simulation crates, the golden re-recorded once. Until it merges, release builds publish no relay binaries (the battery gates the publish), which public.guide's follower needs; the next release waits for it. Lesson: a platform the tests never ran on is untested; run the battery on every platform we ship.


## 2026-11-29

**Decision:** v0.1575.0 released (b8eb682e9, tagged, archived, check-delivery OK): the phone app installs its own updates (three critic rounds plus a follow-up: by itself on Wi-Fi with a mobile-data opt-in, the signed manifest read before ANY install and its hash enforced while streaming into the session, suspect once a signed record has been seen, never with unsent words via src/gui/drafts.rs), the Your home page (companion rung 1), flood defense (four critic rounds: allowances by role, room kept for members with a proving pool, a mark only ever adds a puzzle, busy addresses evict their own oldest, 3 s limits on every pre-sign-in send and close with a live-socket backstop, a BLAKE3 sign-in puzzle under attack; residuals documented: ~63 addresses through the pool, the onion's 10x edge allowance, one bad neighbour at a shared address; per-circuit onion addresses and a per-member pass are next rungs), deterministic simulation maths (Microsoft's ln was one bit off on 64 of 28,011 inputs; det_math over libm, a lint, the golden re-recorded; proven on the Linux x64 and arm64 relay jobs, run 46239050633), owner round 10's last residuals, the arm64 server, and wave 1's seam fixes. Checks: lib 7,051, rig 2,153, lints, relay build, verify-runtime 3/3 no panics. Frame times under load vs v0.1574.0: blue-marble 42.7 -> 40.9 ms, fuji-forest 52.3 -> 57.3, ocean-storm 39.3 -> 45.5: indicative only (agents compiling during both), but glam's libm feature (renderer included, by feature unification) and rapier's enhanced-determinism are suspects: measure on a quiet machine with perf capture, and if it is them, scope the cost (5% rule). Open: the loose-ends branch back for two medium fixes (desktop profile fields validated before save so a bad one never blocks a privacy save; a native public/friends-only choice per field, location friends-only by default); the auto-update improvements agent running; Rust 1.100.1 pin switch after these merge; operator questions to ask once: where Social Links and Streaming on the Profile page should be saved, and the native vs website 'Identity' naming.


## 2026-11-29

**Decision:** Frame-time question from v0.1575.0's runtime check settled on a quiet machine (no agent compiling): verify-runtime on the archived v0.1574.0 and v0.1575.0 exes, alternated twice each (--allow-other-build). Means: blue-marble 38.8 -> 39.3 ms (+1.3%), fuji-forest 50.5 -> 50.6 (+0.3%), ocean-storm 40.2 -> 41.1 (+2.2%). All under the 5% rule and mostly within run-to-run noise, so det_math, glam's libm feature and rapier's enhanced-determinism cost effectively nothing; the earlier 5-6 ms gaps were build load. Lesson: compare frame times only on a quiet machine, alternating builds; numbers taken while agents compile are not readings. Also: the update-improvements agent said git.united-humanity.us's certificate does not cover the git subdomain; checked, it does (CN and SAN git.united-humanity.us, verify 0): no action.


## 2026-11-29

**Decision:** Rust pinned to 1.100.1 (the operator: 'Yes.' to downloading it, 2026-11-28): installed on the PC and both servers on 2026-11-28 (rustup toolchain install, servers first per docs/SOP.md), rust-toolchain.toml switched after the batch merged; just verify and just verify-relay pass on it. url was already at 2.5.9 in Cargo.lock (picked up by an earlier merge), so nothing else changed. The update-improvements agent (smaller downloads, resume, hold) is back for the critic's fixes: holds read in every state and before every hand-off, a fallback to the whole APK when raw.githubusercontent.com is blocked, holds kept for the version picker, the passphrase box's undo history cleared, plan only when downloading, refuse an update APK the manifest no longer lists, all-or-nothing move-in.


## 2026-11-29

**Decision:** Operator's answers before bed: the Organiser mockup NOT approved ('I'm not sold on the design yet. Doesn't feel quite right at the moment.'; discuss again, do not build). Social links and Streaming: yes, and more ('one place to link them all ... track when people are streaming on other platforms like Twitch/Youtube/Rumble ... the "streaming live now" status and a link to view them. Best if they can be watched on in-game displays.'). Rename the website's Identity tab to Personal details ('for now'). The suspect-unsigned-release rule: leaning yes, asked for detail (explained: protects against a release published without its signed record; such a release is not installed by itself and the line warns, a tap still installs). Overnight agents dispatched: profile links + live-status research and plan + the rename; per-circuit onion addresses (flood defense's next rung); companion rung 2 (the actions contract); DM forward secrecy rung 1 (conformance KATs first); the KISS pass rung 1 (farming/automation.rs and a survey into docs/design/kiss-pass.md); Tor direct DMs research scan; BUG-412 (the only game-booting agent). The update-improvements agent is fixing its critic findings; the rest of the update list (charging, frequency, What's new, own servers, desktop parity incl. the desktop data-files bug) follows its merge. Rust 1.100.1 deployed (deploy green, /health 200).


## 2026-11-29

**Decision:** Overnight merges onto local main (unpushed until just verify passes on the batch): companion play rung 2 (9c83589f2, the home's actions and one judge), BUG-412 (ca83d88ab, a wall screen's dev-IPC scroll now answers at rest, so the screens rig clicks the header it found), the update follow-ups (1db4577c5 holds that cannot be read delete nothing and files move in only after a fresh hold read; c14e732c7 the hold form never at a phone layout, the phone sweep machine-independent), the release-list fix (361c2b93f, below) and the KISS pass round 1 (e27683947, ~2,900 lines nothing used, a new check-unreferenced lint, docs/design/kiss-pass.md). BUG numbers collided (four branches each took BUG-430): main keeps 430 (desktop update replaces only the exe), 431 and 432 are the update agent's, companion's became 433, the onion branch's 434, KISS's 435, the links branch's will be 436; scratchpad renumber-bug.js renumbers only a branch's own added lines. Critics: companion rung 2 has five real defects (refused actions stored unmetered, the ship's machines switchable from a household, BUG-433 misdiagnosed because machine_levels already restored the recipe, settings never pruned while ids are reused, enforce skipping the keep range): sent back to its agent. Onion door: core isolation holds; five defects around it (the 50,000 cap turns memory exhaustion into a sign-up lockout for everyone, full keys stored so the table can reach ~1 GB, the setup script's awk deletes the operator's own PoW defence and neighbouring services, the copyright form's daily total per circuit, no port-collision check): sent back. DM forward secrecy and profile links have critics running. Found while fixing a rig failure: scripts/lib/release-files.js walked the disk, so on the operator's PC the release list held ~16,000 downloaded music-pack files plus a hand-run relay's relay.db, vapid_private.key and owner-claim-code.txt. Releases build on GitHub from a fresh checkout, so nothing ever shipped them, but any locally made list would have: now only git-tracked files ship (deny by default), and /data/models/packs/ is gitignored. The KISS agent noted that seed-tasks's first commit (2026-03-13) held a default API secret, still in public git history; checked masked: the 2026-03-16 version already took it as an argument; whether that value was ever the live secret is the operator's to judge.


## 2026-11-29

**Decision:** Pushed the first overnight batch (b2238552a) after just verify passed on it (0 warnings, 7,139 lib tests, lints, rig tests, KATs). Then merged: DM forward secrecy rung 0 + the v3 key schedule (edd959cd4; critic refuted nothing; its five low findings fixed, the big one a random 12-byte wrap nonce so a rolled-back device, e.g. a restored backup or VM snapshot, can never repeat a key and nonce under AES-GCM; no secret's bytes leave the crate); the onion door (45addef77; critic's five defects fixed: a full new-accounts table now drops its least recently active address instead of putting every newcomer in one shared five-an-hour bucket, keys stored as 16-byte digests, the setup script rewrites only its own three torrc lines and refuses a port clash, the copyright form counts the whole onion as one); companion rung 2's critic fixes (cc3f97543: refused presses metered and never stored, only the owner's answers kept and bounded, the ship's machines refused as not the home's, one record for a machine's recipe with the station from the machine type's data, a removed machine's settings forgotten, one validity check shared by the judge and enforce; BUG-433 rewritten honestly: the pick was never lost, the defect was two records and a station taken from the current recipe). The profile-links critic found a real leak that predates the branch: placeholder names (Player, Anonymous, DesktopUser_NNNN) share one profile row, so anyone signing in under one received the private fields saved under it (location and the privacy map on the live relay today; friends-only links on the branch); sent back with seven more (released names inheriting private fields, the web merge resurrecting a public link, the federation copy not narrowing socials, twin disagreements on duplicate keys and number forms, format characters and IDN display, the live time unbounded, friends unable to see links while the owner is offline). Lesson on merging generated files: `git checkout --ours` on a conflicted crate card drops the other side's hand-written hunks too; resolve only the conflict blocks (scratchpad resolve-theirs.js) and regenerate.


## 2026-11-29

**Decision:** Released v0.1576.0 (72314f761, the second release of 2026-11-29; v0.1575.0 was 01:09 Pacific) with the overnight batch: smaller phone updates and their follow-ups, companion rung 2 with its critic fixes, BUG-412, the KISS pass, tracked-files-only release lists, the onion door (off by default), DM conformance and the v3 key schedule (not wired). Checks on the tree: release build, relay check, lints, 2,172 rig tests, 7,174 lib tests, verify-runtime 3/3 with 0 panics (frame times contaminated by agents compiling, not readings), verify-screens 14/14 (the first full pass since v0.1549.0). Archived and delivered (check-delivery OK). Also moved two April agent guides that still instructed agents (ENGINE_REFERENCE.md, multi-agent-development.md) to docs/history under superseded headers and removed .claude/next-session-prompt.md. Still in flight: profile links + live status (fixing the critic's eight findings, among them the pre-existing placeholder-name leak of location and the privacy map on the live relay); the rest of the auto-update list (charging only, how often, What's new, our own servers, desktop parity incl. BUG-430, BUG-432). Both go in the next release (tomorrow at the earliest, the two-a-day limit); the links branch's relay fixes deploy on push once merged.


## 2026-11-29

**Decision:** v0.1576.0's CI: every build green (desktop, Android incl. the update APK, both relays, data archive and manifest, Pages, VPS deploy, Verify); only Advisories red, from RUSTSEC-2026-0620 published today (curve25519-dalek scalar multiplication bug in the AVX-512 backend, all versions 1.1.0 to 5.0.0, patched only in >=5.1.0, no 4.x fix). Read from the advisory and upstream issue #934: our builds do not use the faulty path. 4.1.3 (under ed25519-dalek 2.2.0: the wallet key and half of the release signature) uses it only when compiled with a nightly compiler, and we build on stable 1.100.1; 5.0.0 (under x25519-dalek 3.0.0 under str0m's DTLS) uses it only with --cfg curve25519_dalek_backend=avx512 or avx512ifma target features, which nothing sets (checked .cargo/config.toml, the workflows, build-apk.sh), and x25519's x-only multiplication is unaffected anyway. Stated worst case is a valid signature or proof reading as invalid, never a forgery. The fix is two crate downloads (curve25519-dalek 5.1.0, ed25519-dalek 3.0.0 on dalek 5, a crypto change that updates cryptography.md and must keep the Ed25519 signatures byte-identical); asked of the operator, not done. Not ignored in .cargo/audit.toml, since the policy there is for advisories that cannot be fixed yet. The profile-links branch's second critic refuted the placeholder fix through /link (a socket could create and redeem a link code for any placeholder name it showed and so pass the new registered-to-this-key gate; revoked devices and a released name's old holder stay connected and can do the same) and found account erase dropping one name's profile while deleting every registration; sent back with six lower findings (per-setting merge, the save racing a release, a compare-and-swap for concurrent saves, the desktop guard reading the offered name, the member directory joining by name, pass withdrawals across devices). The links merge stays local and unpushed until that fix lands.


## 2026-11-29

**Decision:** Local main (unpushed) now holds the links merge 085d4efce + its round-2 fix 38d7d2c05, and the rest of the update list 0ff37129c (charging only, how often, What's new, our own servers, the desktop's data files for BUG-430, Settings fits a phone for BUG-432); just verify passed on each merge. Push held until: (a) the updater agent fixes its critic's findings (a held release still running after the desktop's automatic swap; a data-sync failure blocking the exe update on a network filtering raw.githubusercontent.com; permanent failures retried forever as 'dropped connection'; edits overwritten without a copy; no byte cap or read timeout; moves through junctions in the shipped-assets rig's data folder; the desktop charging stop and Linux battery scope; no floor on how often); (b) the links agent fixes round 3 (a pass withdrawal stops counting once the withdrawing device is revoked, and calls/DMs/trades still check passes per key; /revoke trusts the shown name and treats its prefix as a LIKE pattern, so `%%%%%%` matches every device, reachable by a socket showing a name it no longer holds after an erase or through the sign-in race; two keys claiming one free name at once; /name-release undone by the client's 1-second reconnect; erase deleting the given name's profile while another key holds it; the placeholder cleanup's case mismatch with NOCASE columns); (c) the operator's answer on the start-up deletion of rows stored under placeholder names on the live relay (asked; put behind a switch, default on, flipped off before pushing if the answer is no). Three critic rounds on one privacy feature each found real defects, mostly in older name, device and pass code it leans on: that area needs its own review pass after this lands.


## 2026-11-29

**Decision:** OPERATOR, 2026-11-29, on deleting the rows stored under placeholder names (Player, Anonymous, DesktopUser_NNNN, any case) on the live relays at their next start: 'Yes, delete.' So REMOVE_PLACEHOLDER_ROWS_ON_OPEN (src/relay/storage/profile.rs) stays on. He asked why Ed25519 is still used (answered from docs/reference/cryptography.md: only the Solana wallet, which the chain requires, and one half of the hybrid release check with Dilithium3, both must verify; the second flagged curve25519 copy is inside str0m's DTLS for calls); the crate update for RUSTSEC-2026-0620 still waits for his yes. On the old API secret he asked which and where: the relay's API_SECRET in each server's /opt/Humanity/.env; offered a hash-only comparison of the March value against the live one (no value shown) or rotation by the SELF-HOSTING.md one-liner; waiting for his choice. Explained the six streaming choices, the five Tor DM questions, the Organiser idea and the suspect-release rule; waiting for his answers. Local main now also holds links round 3 (bf4222edd) and the updater's fourth look (d0c12a66e); just verify and verify-relay pass on it. Round 5 for both is with their agents (links: the withdrawal cap broken by fan-out, in-memory status, holds on link redeem; updater: the base record needing a release manifest most releases lack, non-idempotent move, rollback destroying later edits, a stale put-back mark). A slip of mine: a cherry-pick landed while a verify was reading the tree; that run was discarded and verify rerun on the final tree.


## 2026-11-29

**Decision:** OPERATOR answers, 2026-11-29 afternoon (recorded in the docs they belong to): crate fix for RUSTSEC-2026-0620 approved ('Yeah, let's fix it.'), dispatched to a worktree agent (ed25519-dalek 2.2 to 3.0, curve25519-dalek 5.1.0, byte-identical wallet addresses and signatures proven by KATs, cryptography.md and THIRD-PARTY-NOTICES updated). The hash-only API_SECRET check ('Yes.'): the March history held two different values (the .sh 39 characters, the .py 64), and both servers' live secrets (64 characters each, different from each other) match neither, so no rotation is needed; only lengths and 16-hex hash prefixes were printed. Suspect-release rule: yes ('Sounds like it'd protect users better than without'); it is built on the phone, and the desktop already offers only signed releases. Tor DM questions: all five recommendations accepted, plain P2P to be a later 'Direct (shows your address)' choice. Streaming: 5 and 6 accepted, in-game watching yes; he asked what the Twitch Developer Agreement commits us to and asked for the YouTube and Rumble contacts and drafted messages: one research agent writes the dated findings and docs/outreach/drafts/. Twitch in-game: answered from embedded-browser.md (the picture is reachable through the operating system's decoder, the AAC sound is the open problem, US H.264 patents expire from December 2026). Organiser: his concern was no month grid; he wants several views like File Explorer (docs/design/tasks.md); the Files page lacks Explorer's Tiles and Content views (docs/design/files-showcase.md).


## 2026-11-29

**Decision:** OPERATOR decisions this afternoon: Twitch 'Agreed. Let's not embed until things are better for us.' (no app registration, no player embed, a link to twitch.tv only, revisit with a legal entity); YouTube letter 'Guess we'll wait for later.'; Rumble's letter goes to support@rumble.com (he opened www.rum.group by hand: its footer lists only that address); the big first download on a bare-exe desktop install: option 2, ask once with the size ('Sure, Let's go with 2.'), sent to the updater agent; brand icons: 'Let's use their real icons. It'll be better for the users that they see the real icons.', then, after the dated finding docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md (18 brands allowed with conditions plus YouTube on channel links; TikTok and GitLab not allowed; LinkedIn only from its own file; Kick and Bandcamp unread), 'Yes, let's download them. Let's make sure they're all the same size pixel wise.': 19 Simple Icons 16.39.0 SVGs, one identical pixel size on both apps (at least Instagram's 29 px minimum), dispatched to a worktree agent. Merged on local main (unpushed): the RUSTSEC-2026-0620 fix (f6635180a; ed25519-dalek 3.0.0 on curve25519-dalek 5.1.0, Ed25519 bytes pinned by known answers before and after, cargo-audit clean; just verify and verify-relay pass), the Twitch agreement and YouTube/Rumble findings with the two letters (b89621ef6), and the brand-logo finding (5ddec9d05). The profile-links agent's sixth round reverted withdrawals to per key (a linked device never sees another device's passes, so cross-key withdrawal is a flow no app has) and made a database error retryable and a hold its own name_held frame; its final review left name_held unhandled on relay-session.js and tasks-app.js and named the real gap: unfollowing on one device leaves passes another device gave working, to be said on screen now and fixed with the device cards of DM forward secrecy rung 1.


## 2026-11-29

**Decision:** PAUSED at the operator's word ('Let's pause development so I can play some video games and hopefully relax.'). State to resume from: local main is ~20 commits ahead of origin, UNPUSHED, last ad7072906 (the profile-links agent's final round: name_held and retry_later handled everywhere, BUG-437 said on screen). The verify of that tree was STOPPED mid-run; re-run `just verify` and `just verify-relay` on main, then push (the deploy restarts the relays, which then delete the rows under placeholder names, approved). The updater agent (worktree-agent-aa6f02acf343e0872) was told to pause and WIP-commit: its pending fix is the sweep critic's three defects (an older finished move finished after a newer one; remove_dir_all not atomic, fix by rename-to-trash; a put back followed by the real start's commit) plus one staging folder at most, the sweep driven through the real start sequence, the phone and files-only paths, and the undo's edit branch with mutations going red. No release until that lands, since the shared move code ships in apps. The brand-logo agent (worktree-agent-a08794fc7b26d6ff6, 19 Simple Icons 16.39.0 SVGs, one pixel size, neutral icons with the platform's rule for TikTok, GitLab, LinkedIn, Kick, Bandcamp) was told to pause and WIP-commit too. Open operator items: none blocking; optional: tell me what kick.com and bandcamp.com/buttons say about their logos; send the Rumble letter (docs/outreach/drafts/) when he likes.


## 2026-11-29

**Decision:** Both agents paused with their work saved: the updater agent at WIP b522ecede on worktree-agent-aa6f02acf343e0872 (one staging folder, rename-to-trash removals, one start() sequence for desktop and phone, the sweep rewritten to drive start(); its new tests not yet compiled, then red runs, docs, just verify, final commit), the brand-logo agent at WIP 9ede81bd6 on worktree-agent-a08794fc7b26d6ff6 (19 SVGs in assets/icons/brands/ with SOURCE.md, licence carve-outs, sites.json logo data, 36/30 px tiles, web tests green; Rust side not yet compiled, then just verify and the profile_links snapshot). No build or game process left running.


## 2026-11-30

**Decision:** RESUMED, and the direction changed. Operator: 'Let's wrap up any game dev we were doing then focus the remainder of our usage on non-game dev, preferably on making the mobile app as feature complete and user friendly as possible. Like we need to get that menu fixed.' A village in the Philippines may adopt the chat and everyday tools as a replacement for services they distrust; a server in Singapore or the Philippines is being discussed (not his current two). Memory project_philippines_pilot. Wave dispatched (scratchpad wk-common-1130.txt holds the ownership): phonenav (navigation-redesign.md rungs 1 to 3 native, rung 4 if room; the doc's questions decided by the orchestrator on its own recommendations: middle dot, desktop keeps two rows by default, the Menu is a page, Android Back closes the Menu and rooms list, the last room saved per server; the web mirror is the next agent), bugshot (a picture attached to a bug report, both apps and the relay; critic review before merge, it is an upload route), pilotgaps (docs/design/mobile-pilot.md, the ranked gaps for a village pilot), phlaw (dated findings: Philippine Data Privacy Act and NPC registration, Singapore PDPA, the cybercrime act's data preservation and Disini, app registration or encryption laws). The updater and brand-logo agents resumed from their WIP commits. Main's verify and verify-relay rerunning on 0bc38967f before the push.


## 2026-11-30

**Decision:** OPERATOR set the order for the phone push: 'There's no info what the village wants. The chat system is the top priority. Followed by a way to organize and vote. Then the marketplace. Then we can consider money stuff.' So after the menu: chat on the phone first (the pilotgaps doc ranks its gaps), then organisations and voting, then the market; money last.


## 2026-11-30

**Decision:** pilotgaps reported (docs/design/mobile-pilot.md, branch worktree-agent-abbd8879085554a7f, 107f7c6f6, docs only, to merge): top gaps C1 messages to a closed phone, C2 prepaid data (APK 169.6 MB, update 43.3 MB, 26 releases in three weeks, the site served uncompressed), C3 no calls in the phone app (no microphone permission), C4 voice messages, C5 typing on the phone (check on his phone), C6 finding and adding people, C7 full-size photos, C8 offline DMs refused and no sent mark, C9 weak phones unmeasured (the GPU expect), C10 joining a server by link; O1 village votes are not one person one vote (trust-weighted, every server member). DONE by the orchestrator: text compression on both servers' nginx (/etc/nginx/conf.d/humanity-gzip.conf: js, css, svg, plain, xml, wasm, manifest; JSON left out on purpose since API answers carry per-person data); chat/app.js 197,290 to 63,232 bytes, shell.js 131,681 to 39,641, /chat/ 68,894 to 18,902; /health ok; to record in scripts/nginx/ and SELF-HOSTING.md once main's verify finishes. WAVE 2 dispatched in the operator's order (chat first): chatreach (C1, C10: stay connected offered at first run and still off unless chosen, a tap opens the conversation, battery-saver guidance, iPhone Add to Home Screen card, a join link that always asks, a data-driven link router), chatphotos (C7, C8: phone-size pictures with hidden data removed, tap to load on mobile data, a sent mark, an outbox never keeping unsealed text on disk), chatpeople (C6: People on the phone, My code QR and link, invite from a card), phonehw (C9, C3: words instead of the GPU stop, the call gap named, the microphone permission at call time, capture on Android, the shared-address fallback examined). Decided by the orchestrator on the gap doc's recommendations: stay connected asked once at first run; a sent mark now, no read marks; who can reach me stays Friends.


## 2026-11-30

**Decision:** OPERATOR answers on the pilot: village voting is one member, one vote with no money involved ('That's good for now.'); the slower update pace on mobile data waits until real people install the app ('While I'm still the only person using it we'll keep updating frequently so I can always test what's the latest.'), so do not build it yet; the village server: a trusted local administrator in the Philippines starts it and teaches others; if it is set up there, that person owns it; if the operator pays for one in Singapore or similar, the operator owns it with that person as admin; more admins and moderators after. The legal findings lean the same way (a server in the Philippines run by a named local person means one regulator, not two). He tries the phone keyboard test (ñ, swipe, voice typing, emoji) the next morning. Main pushed at 0bc38967f after verify and verify-relay passed; the gap list and the four legal findings merged; compression recorded in provision-vps.sh and SELF-HOSTING.md.


## 2026-11-30

**Decision:** Wave results. Merged and pushed: brand logos (6218aca3b), people and My code (9e7e5bc61). Merged on local main, unpushed until the combined verify and the remaining critics: chat photos/outbox (b81e0e848, BUG-439), weak phones and calls (3cea50ec3), the phone menu (9db9e4b3b), each server says who runs it (a917b8b7d, BUG-440; the live public.guide nginx logs cut from 14 to 2 rotations by hand, backup in /root). TAKEN OUT of local main before any push (rebase, never pushed): organisation decisions, after the critic refuted its core rules (an admin flips a closed vote by voiding the voter's acceptance; backdated invitations add voters after the close; a phone clock set back defeats the close guard; the two apps' CBOR decoders read hostile entries differently; the opener picks the electorate; the copied quorum is unchecked). orgvote2 dispatched to fix it in the same worktree (history-based electorate, a close act that makes a result final, strict canonical CBOR in both apps, quorum checked against its type), findings in scratchpad review-orgvote/FINDINGS.md. The updater's round 7 (87266c05c) was refuted on three claims (the left-out Download during an update targets the running version and trashes the new release's staged files: HIGH, and that code is already on main, unreleased; a roll back during a newer download; a missing staged file guessed moved; no fsync and a non-atomic put-back mark; stale before-copies; phone::discard in place): updater8 dispatched in the same worktree; NO RELEASE until it lands. Memory feedback_signed_log_rules. Still out: the chat outbox critic, the bug-picture critic, chatreach.


## 2026-11-30

**Decision:** Bug pictures (branch worktree-agent-a14e86672a8c23e4f) NOT merged: its critic found a server memory exhaustion through the upload route (the header read decodes a PNG iCCP profile to 512 MiB under default limits, no concurrency limit, reports postable unsigned), and that the shared picture-metadata strip on MAIN is a deny-list that keeps JPEG trailers after EOI, APP2/6/11/12, Exif after start of scan, PNG private chunks, WebP others (a released privacy defect in uploads), plus default-limit picture decodes in the native app (a 509 KB PNG costs 533 MiB to view). picsafe dispatched for the main-side defects (allow-list strip in Rust and JS with one hostile fixture; one limited decode helper for every network picture). The bug-pictures fixes (semaphore, header-read limits, storage and backup cost, read connection, orientation, signing and limiting POST /api/bugs) wait for after the 2026-12-04 reset, as does orgvote2 (paused with its design in the worktree's handoff note, commit 62db45340). chatphotos2 fixing the outbox critic's four findings (room lines in one burst refused, Send before sign-in strands DMs, an uncapped PNG decode on the sender, DM bursts refused for good). Usage 87% at this point: the release waits on updater8; findings files in scratchpad review-*/FINDINGS.md.


## 2026-11-30

**Decision:** OPERATOR answers: (1) a vote nobody closed: 'Let's go with not yet.' (only members allowed to open votes close one); (2) vote durations: 'A vote could be set to last minutes, hours, day, weeks, months, indefinitely. An indefinite vote could just shift as time passes ... might be something we could use in the game. Like where to focus efforts or spend resources.' Both written into the orgvote2 handoff note (commit 9771b2b8f in that worktree) for after the reset; (3) 'We'll also want to check other areas that might be trying to do stuff during sign-in that could break things if sign-in isn't finished.': an audit of every send before the identify is accepted, both apps (queued); (4) the updater's Start over button: 'Might be worth preemptively adding. Murphy's Law' (queued, an updater rung after this release); (5) files dropped when a bad update is undone: 'Let's leave it is.' (6) 'New day' means he slept, not a calendar date: memory feedback_time_calibration. Merged on local main awaiting the check: chatreach (5d2337a30), the outbox fixes (0053e8a37, BUG-441). Ready to merge: updater8 (4b709b118, all six findings fixed with fixture states built), picsafe (allow-list strip in Rust and JS with one hostile fixture; humanity_protocol::picture_decode at 64 MiB for pictures from others; BUG-439 on its branch, renumber; to fold with chatphotos2's src/gui/widgets/picture_decode.rs into the shared one after main is pushed).


## 2026-11-30

**Decision:** Colour profiles in pictures: removed for now (operator: 'Works for me. Keeping it removed for now.'). After the reset: keep the well-known standard profiles (sRGB, Display P3) recognised byte for byte and drop every other (a calibrated profile is unique to one device and links photos; the profile chunk also hid the 528 MB decompression trick, which the operator called 'a good safety thing too to prevent nuking peoples devices from malicious actors'). Fetching the official sRGB file from color.org needs his OK first.


## 2026-11-30

**Decision:** v0.1577.0 released and delivered (80414065f): the phone menu, chat reaching a closed phone, People and My code, phone-size pictures and the offline outbox at the relay's pace, the join link, weak phones and calls, brand logos, each server saying who runs it, the updater's seventh and eighth looks. Checks: verify on the tree, verify-relay and verify-phone-web on the merged batch, the release build, relay check, lints, verify-runtime 3/3 panics 0. The first release of 2026-11-30 (v0.1576.0 was 2026-11-29). Next: picfold (the picture strip allow-list and the shared limited decoder, folded with chatphotos2's helper) for a second release today; after the reset (2026-12-04): orgvote2 (its design and the operator's answers in its handoff note), the bug-pictures fixes, the sign-in audit of both apps, the updater's Start over button, standard colour profiles kept by exact match, the phone pages' layout faults (budget 266), TURN over TCP 443 for UDP-blocked networks, the navigation's web mirror and rung 4.


## 2026-11-30

**Decision:** v0.1578.0 released and delivered (810ce76c4), the second release of 2026-11-30: the picture strip as an allow-list in both apps and one limited decoder for every picture from others (BUG-442, picsafe folded with chatphotos2's helper by picfold; the squashed tree was identical to the agent's verified tree). No agent is running. Waiting on the operator's phone test of v0.1577.0/v0.1578.0 (menu, keyboard, notices, calls, People, pictures) and his 'Who runs this server' record. Everything else is queued for after the 2026-12-04 reset (list in j428).

