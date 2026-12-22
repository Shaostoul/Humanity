# Docs to update: code that landed, for the cloud project

This file hands work from the code sessions (on the operator's PC and laptop) to the HumanityOS
cloud project, which writes everything except code (`docs/ai/cloud-project.md`). The operator,
2026-12-18: "Since you're focusing on code and the claude duet is focusing on everything else,
make sure you inform the duet to update docs as you develop them."

## How it works

- **Whoever lands code on main adds an entry here in the same commit.** That is the orchestrator
  when it merges a session's branch, or a session that lands its own work. Each entry gives the
  date, the commit, what changed in plain words (what a person now sees or can do), and the docs
  it leaves out of date that the change itself did not fix. To find them, grep the page's,
  setting's or file's name in `docs/user/`, `docs/admin/`, `data/help/` and `docs/OVERVIEW.md`.
- **The code change still keeps its own design doc and agent docs true in the same change** (the
  Router in CLAUDE.md), so the next agent never acts on a stale one. It also records its own bug
  in `docs/BUGS.md`. Everything else goes here:
  - the user and admin guides;
  - the in-app help and how-tos, and the glossary;
  - `docs/FEATURES.md` and `docs/STATUS.md`, when the change did not touch them;
  - the overview and the outreach notes.
- **A cloud thread takes entries from the top.** It updates the docs against the code, adding a
  dated "Checked against the code" line where the doc carries one, and deletes the entry in the
  same pull request. Several entries for one doc can share a pull request.
- **Coming** lists code still on a branch. Leave its docs alone until it lands, or they get
  written twice.

## To update

### 2026-12-21, "Simplified Chinese: a translation that knows its English" (words-i18n.md section 9)

What a person sees: choosing 简体中文 shows most of the app and the website in Chinese; a line AI
translated the language, no native speaker has checked it all, with a button to the Bugs page for a
correction, sits beside the choice in the first run and in Settings; a line whose English has
changed shows the new English until it is translated again. For whoever writes English words:
nothing to do. A changed or deleted line never fails a check over the Chinese;
`node scripts/i18n-translate.js status` says how many are outdated. Updated in the commit:
words-i18n.md, FEATURES.md, SELF-HOSTING.md (the `/data/` compression), the modder guide
translations.md and their Library copies. The longer texts (the dictionary, the help beside each page,
the how-tos) are Chinese too, as files under `data/i18n/zh/` (words-i18n.md section 10; how-to.md's
Languages line), and so are twelve Library documents and the words of the report window, the message
and file warnings and the protected setup, and the chat's command list. The website's chat, Files,
Settings, Server settings, Watch and Websites pages and the desktop's tool pages no longer hold words
in their code. A Library document AI translated says so under its title. Task labels and note tags now split on the Chinese commas
as well. Out of date by this change: none found (no other guide names the languages).

Second part (2026-12-22): the game's own things are Chinese too: 1,545 items, the recipes, plants,
creatures, abilities, effects, trade goods, foods and quests, as `data/i18n/zh/items.csv.json` and its
neighbours (words-i18n.md section 10, "The game's own things"; the modder guide translations.md says how
to do another language). A new item or recipe needs nothing for this: it shows in English until
`node scripts/i18n-translate.js batch zh --texts "things in the game"` is run and answered. Big numbers
are said in a language's own steps (`earth_market.steps`).

Two of the app's own sentences were false about someone's safety and now say what is true, words only,
each logged in BUGS.md with the fix wanted: the website's "Protect Key" (a readable copy of the key
stays in the browser) and the Studio's Go Live (it always sends the whole window to the HumanityOS
server; the help topics had called it a rehearsal that sends nothing).

English the translators read closely and think is wrong; each to be checked against the code, then
put right (its Chinese then shows as outdated until it is translated again):
- `docs/user/what_is_protected.md`, "What is kept private": the code has since 9 December removed
  the dates of MP4 and MOV films and the hidden details of WebM, MKV, TIFF and DNG files as well,
  and the website asks before it sends a HEIC or AVIF picture.
- `docs/outreach/who_can_read_your_messages.md`: "When the law asks" says group chats are never older
  than 30 days, but they never expire (what_is_protected.md is right), and blocked addresses stay about five weeks, not three days;
  "Quiet notices": the
  locked-screen line has been on by default since 1 December.
- `docs/OVERVIEW.md`: "Your identity and privacy": notes do leave the device, sealed, through
  settings sync, and mail is deleted read or not; "How it is built": not every word is in
  `en.json` yet.
- `docs/user/getting-started.md`, "Who is it for?": `../ai/` is no Library link.
- `docs/legal/content-policy.md`, the operators' section: the button is "Delete post".
- The how-tos (their review hash means each change needs its second reader again):
  `change_furnace_filter`'s two "Stop and call" lines say only "call 911"; `test_jar_seals` gives
  "each 1,000 feet higher" and `boil_water_safe` 6,500 feet and 1 quart with no metric beside them.
- "Messages are end-to-end encrypted" (the protected setup's and the warnings' screens,
  `data/gui/safety_presets.json`, `docs/design/blocking-and-safe-mode.md`) is too broad: direct and
  group messages are, channels are not.
- `docs/design/privacy-notice.md` and `docs/design/unlock-and-recovery-phrase-ui.md` (section 6): a
  passphrase does not take the plain copy of the website's key away; see the "Protect Key" entry in
  BUGS.md.
- The website's chat, small: `chat.help.group_*` describe commands that now only point at the Groups
  tab; `chat.controls.people_detail` names sections the list does not have;
  `chat.controls.account_detail` is a developer's note; the first-run guide's `profile_body` and
  `reopen` place your name and Help in the sidebar.
- `federation.alone_any_time`: a new peer server starts at trust 0, so nothing federates until it is
  raised to 2. `server_settings.all_actions.runs_at_web` sends a person to a panel "on this page" for
  `system.data_files`, whose panel is on the Files page. `planet_tuner.no_planet_line`: Travel is on
  the Cheats page. `studio.remove_source_hint`: the source goes from every scene, not Preview only.
- `docs/design/apps-page.md` line 116 (`WINGET_MISSING`) and `docs/design/dev-pages.md` line 119 with
  the `data/gui/dev_tests.json` comment: `label` now matches a row's English name.
- Big files between two people: `chat.big_file.over_limit_line` ("straight to ... instead of through
  the server") and `chat.transfer_rows.comes_straight` are not true by default: the file passes through
  the server's call relay, which keeps nothing (`chat.big_file.direct_setting_off` says it right). The
  same sentence is in `src/net/file_offer.rs`, `src/engine/file_transfer.rs` and the spec their tests quote.
- The Ops page lists `just build`, `dev-desktop` and `build-desktop`, which do not exist, and Tauri.
- The technical front page: one crate and no workspace, an Ed25519 wallet label, a guardian setup.
- The download page: 380 MB in one place and 600 in another; opening the app on a Mac by right-click
  and Open, which macOS no longer offers for an unsigned app (check on the current macOS first).
- Some lines say "Settings > Security"; the desktop's Settings has no such section.
- The Accord's closing line ends in a stray ", Michael Boisson" (check how the Accord is versioned
  and hashed before touching it).

### 2026-12-18, the home and ship design docs: fold the overlaps (the operator's ask)

Not a code landing: a cleanup the operator asked for. When the home pod landing (3ee6b2c90) had to
touch 34 docs, he asked: "Can we condense this? Why so many docs?" Most of those edits were one or
two lines, because each design doc names the files it reads at its top. But the home is described
in four overlapping design docs, and the ship in more:
- `docs/design/minimum-home.md` (81 KB), `docs/design/home-grid.md` (36 KB) and
  `docs/design/home-and-ship-structure.md` (27 KB); **the fourth this list named, and five more
  superseded home docs: done 2026-12-20** (folded into `home-grid.md` section 17 and deleted,
  every operator quote and live decision moved with its date, every link redirected);
- `docs/design/habitat-generation.md` (20 KB), which `docs/design/ship-generator.md` looks to
  have overtaken;
- `docs/design/mothership-master-plan.md`, now over 250 KB with 3.22 (the fleet as a train).

Propose and make the fold: one design doc for the player's home (what it is, its sizes and rungs,
the grid and lift it stands on), one for how ships are generated, and the master plan split so its
decisions read apart from its research (the research can move under `docs/reference/research/`
beside the scripts). Keep every decision and figure, with its date and source; redirect every link
(`node scripts/check-doc-links.js` at 0), update `docs/design/README.md` and each code file's
pointer, and rebuild the Library if a folded doc is in `data/library/catalog.json`. The design
lanes are mid-work in the master plan (3.22, fleet design) and `ship-generator.md` (colony ships):
fold those two last, after asking the orchestrator which lanes are still writing there.

### 2026-12-18, the docs condense pass: less to read for every agent (the operator's ask)

Not a code landing. The operator: "Are there any other docs that we should clean up? Maybe that we
can condense? Maybe it'll save tokens and reading time?" The orchestrator measured what agents read
and did two parts itself: the journal (131 KB to 31 KB, 52ee1e8c2) and a CLAUDE.md trim (on a
branch, landing after review). The rest is yours, ranked by how often it is read:

1. **`docs/PRIORITIES.md` TIER 0:** done 2026-12-19 (144 KB to about 6 KB, and the fenced arcs to a
   line each; the old text word for word in `docs/history/priorities-archive-2026-12.md`).
2. **The agent docs local sessions read on every compile or release:** `docs/ai/builds.md`
   (47 KB), `docs/ai/release.md` (41 KB) and `docs/ai/orchestrator.md` (33 KB). Cut repetition
   and move incident stories to `docs/history/gotcha-incidents.md`, keeping every command, path,
   number and rule. Start after the CLAUDE.md trim lands, since it may move text into them.
3. **Superseded design docs:** done 2026-12-19 for the twelve `docs/design/README.md` listed as
   superseded (each successor ends with "Earlier documents this replaces" and the commit). Then 29 more
   outside docs/design (docs/game, network, native, contributor, reference), the same way. Left
   bannered on purpose: `docs/game/humanity_one.md` and `docs/game/ship_zoning_transit.md` (their
   successor, mothership-master-plan.md, is being written in by an open lane),
   `docs/admin/turn-rotation.md`, `docs/native/in_game_browser.md` and `docs/game/crypto_exchange.md`
   (superseded only in part, or still the record of a decision).
4. **Old drafts:** done 2026-12-19 (the org-round8 drafts v13 to v16 deleted; its README names
   the commit where each can be read).
5. **The largest design docs:** split each into its decisions (what the code must follow) and its
   dated logs and research (moved under `docs/reference/research/` or `docs/history/`), so a
   lane that reads the doc reads only the first part. In order of size: `files-showcase.md`
   (259 KB), `ship-homes-and-logistics.md` (224 KB, with the home docs fold above),
   `character-animation.md` (173 KB), `blocking-and-safe-mode.md` (163 KB), `music.md` (152 KB)
   with `music-page.md` (95 KB), `intro-departure.md` (151 KB) with `game-setting-and-intro.md`
   (95 KB), `platforms.md` (129 KB), `typography.md` (125 KB), `quest-chains.md` (124 KB) and
   `navigation-redesign.md` (108 KB; check what the four corners work has overtaken). Check
   whether each pair overlaps enough to merge.

Leave alone: `docs/BUGS.md` (1.3 MB), `docs/FEATURES.md` (826 KB) and `docs/ai/code-map.md`
(453 KB, generated) are only ever searched, so their size costs nothing until a line is read; the
player guides in `docs/user/` are content, not agent reading. One pull request per numbered item,
smallest first, keeps each reviewable.

## Coming (still on a branch: leave these docs alone)

- **Bug fixes**: each fix adds its own entry when it lands.
- **Four corners, the rest**: the "You are here" line naming a corner's realm, a realm holding one
  page opening it straight from its corner, and the title menu drawn as the four corners for
  people who use them (the four corners lane, in that order). The chat box (13.17) and the top
  left's Back and Forward beside Life (13.19) have landed and their docs are done.
- **The fleet as a train** (2026-12-18, the mothership master plan's section 3.22): a design
  proposal, with nothing built, waiting for the operator's answers to its questions 23 to 30.
  Question 31 was decided on 2026-12-19 in two steps: the rings are bare (1.11), then no shield
  water anywhere, the discs, skirts and collars included, with a storm refuge on the deck below
  each home (1.16); the player-facing word stays "mind". The research's section 12 and
  game-setting-and-intro.md 2.1 carry it, and no player guide describes radiation doses yet.
  It proposes one standard ring of about 100,000 homes, rings riding a still spine between two
  still discs that build them, still homes and a hub on the discs, the jump field between the
  discs, one ring a leg, and food by sunlight piped down the axis. Corrected the same day after
  an independent check (the ends closed by the discs' faces and collars, the ring's energy,
  the hull materials, the sunline, the drive sized by power); nothing outside 3.22 and its research
  quoted the old figures. When he decides and the generator builds it, these go out of date:
  - `docs/user/creating/ship-and-home.md`: the order's new fields (`width`, the round-the-ring
    vaults, `head` and `tail` discs) and the disc files (with no water since 1.16);
  - `docs/user/story/what_is_made_up_in_this_game.md`, item 3: the jump carries everything
    between a train's two yard discs;
  - the in-app help and the glossary: "sunline", "yard disc", "end disc", "mirror-relay
    window";
  - if the fleet ledger's rungs are built, the Fleet ledger page's help.

### 2026-12-21, "The roof's vaults run round the ring, on 2 m panes of coated glass" (ship generator, master plan 1.21 and question 40)

- **What changed:** the steel ship's glass roof is turned. Its vaults now run round the ring,
  each arching along the ship from one valley to the next over every third street (222 m), so
  from a plot the dark ribs run toward the ship's open ends and the view along the ring passes
  between them. A gutter rings the ship over every third street and the columns stand in those
  streets, not on the cross paths, every 28.5 m round so none stands in a home's car berth or
  gate's walk (`gen_rules.ron`'s new `roof_column_clear_m`). Which way the vaults run is a field of the order
  (`runs: Round(streets_per_vault: 3)` or `Along(blocks_per_vault: 1)`), and the Maps page's
  ship lineup changes it with two buttons. The panes are 2 m between round ribs with no mullions
  (question 39), and the glass is coated and laminated (four surfaces), drawn passing less light
  the more slantwise it is seen (`looks.ron`'s new `surfaces` and `coated`). Fixed in the
  commit: the design doc (ship-generator.md), FEATURES.md, the modder guide ship-and-home.md and
  its Library copy, and a dated line under question 39's cost in mothership-master-plan.md.
- **Out of date:** the master plan's figures worked with the 0.3 t roof: 1.14's hull (45.6 kPa,
  592 mm; the generator now 55.6 kPa, 722 mm), 1.18's 0.72 Gt (the generator 0.89), 3.21.7's
  hull loads (255 and 43 kPa; the generator 266 and 55), and 1.21's "columns every 21 m" (28.5 m,
  to clear the berths). A help topic or guide that describes looking up at the roof may want the
  turned ribs.

### 2026-12-22, "Tram lines under every third cross path, and a public stair over each stop" (ship generator, home-grid.md 12.6)

What a person sees: on the Maps page, the ship lineup's "Rail along the ring" is now "Tram lines
along the ring, under the floor", and "Freight lanes under the floor" is gone (freight goes round the
ring in the hangars). The ship's 218 public stair plots stand over the tram's 210 stops, 8 spread
elsewhere; homes near Main Street, the parks and the other shared plots did not move. Nothing of the
trams can be ridden yet. Updated in the commit: ship-generator.md, home-grid.md section 14,
FEATURES.md, the modder guide ship-and-home.md and its Library copy. Out of date:
mothership-master-plan.md 1.12's freight lanes under the homes' backs (they go in the hangars).
