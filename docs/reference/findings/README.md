# Findings

Dated research notes on questions with a legal, regulatory or licensing edge.
One file per question, written the day the research was done, never quietly
updated afterwards.

## Why this folder exists

The operator's reason, in his own words:

> If there's something legal or similar then we should research it and create a
> document of what we find, whether it's ok or not. That way when we inevitably
> have to discuss the subject again we can see where we found the information and
> what we found. We should also date our findings as to clearly identify the last
> time we looked. That way if something changes and we're approached we can see
> the date we researched and compare it to the date that the change occurred.

The point is not to be right forever. It is to make it possible, later, to tell
**which kind of wrong we were**. When a question comes back around, a reader
with one of these files in hand can separate two very different situations:

- **The world changed.** The patent expired, the pool restructured its rates, a
  platform changed its terms. Our finding was correct when written and is now
  stale. The date proves it, and the fix is to research again.
- **We were wrong.** The source said something we misread, or we never found the
  source that mattered. The quotations prove it, because a later reader can go
  and read the same words we read.

Without the date, those two look identical, and every old conclusion has to be
re-derived from nothing. With it, most of them can just be re-checked.

There is a practical edge to this too. If someone ever writes to the project
about a codec, a format or a protection scheme, the reply can say exactly what
we looked at, exactly when, and what we concluded. That is a much better
position than remembering.

## The rule as CLAUDE.md stated it (operator, 2026-09-19)

(Moved here from CLAUDE.md on 2026-12-12, word for word, when the operator had it trimmed: "Yes, trim it". CLAUDE.md keeps the rule's name and a short form.)

**RESEARCH A LEGAL QUESTION, THEN WRITE IT DOWN AND DATE IT (operator,
2026-09-19).** Verbatim: "If there's something legal or similar then we should
research it and create a document of what we find, whether it's ok or not. That
way when we inevitably have to discuss the subject again we can see where we
found the information and what we found. We should also date our findings as to
clearly identify the last time we looked. That way if something changes and
we're approached we can see the date we researched and compare it to the date
that the change occurred."

So never answer a licensing, patent, terms-of-service or similar question from memory or from a
design doc's summary of it: go to the primary sources and write a dated
`docs/reference/findings/<YYYY-MM-DD>-<topic>.md` with the required parts in
`docs/reference/findings/README.md` (each finding carries its source link, that source's own
date, and a QUOTATION of the words that carry the meaning). **A NEGATIVE finding is worth as much
as a positive one:** write down what is NOT allowed, so the next session stops arguing with a
settled answer. **A design document's conclusion is not a source** (2026-09-19: the codec policy
in `docs/design/media-player.md` was quoted back at the operator as though it settled whether the
project could ever play Twitch, when it was one agent's reasoning he had never been asked to
weigh): cite the pool, the licence or the statute, and never attribute a decision to the operator
that he did not make.

## File naming

```
docs/reference/findings/YYYY-MM-DD-short-topic.md
```

The date is the date the **research** was done, not the date of any later edit.
It goes first so the folder sorts chronologically.

Do not overwrite an old finding when the answer changes. Write a new file with
the new date and, in it, link back to the one it supersedes and say plainly what
moved. The old file stays: it is the record of what we believed and why, and it
is the thing that lets a later reader date a change.

## Required parts, in this order

1. **The question**, in one sentence. If it takes a paragraph, it is more than
   one finding.
2. **The research date, stated prominently at the top**, before anything else a
   reader might act on.
3. **The short answer**, up front. A reader in a hurry should be able to stop
   after this section and not be misled.
4. **Each finding, separately**, carrying three things every time: the source
   link, the date that source was published or last updated, and a quotation of
   the words that carry the meaning.
5. **What is still unknown, and what would settle it.** Name the specific thing
   that would answer each open question, and what it would cost. "Ask a lawyer"
   is a legitimate answer; "unclear" on its own is not.
6. **Sources you could not reach.** Every 404, paywall and block, by URL, with
   what you were hoping to get from it. This is not an apology, it is a
   work-list for whoever researches next.
7. **What it means for this project**, split into what is **certain** and what
   is a **judgement call**. Keep these apart. A later reader must be able to
   accept the facts and reject the opinion.

## The rules

**Quote, do not paraphrase, and never from memory.** Open the source, read the
words, copy them exactly. A summary is your reading of a source; a quotation is
the source. When a finding turns out to be wrong, the quotation is what lets a
reader see whether the source was wrong or we were. Copyright limits apply, so
quote the passage that carries the meaning and no more, and reproduce quoted
text exactly as written, punctuation included.

**Date every source, not just the document.** "Retrieved 2026-09-19" is not the
same as "published 2013" and the gap between them is often the whole story. A
licence written in 2014 and a patent table edited three days ago carry very
different weight.

**Where sources disagree, show both.** Do not resolve a conflict silently in
favour of the one you prefer. Quote each side, say which you find more credible
and why, and label that as a judgement. A reader who disagrees with your
weighting can then reach their own conclusion from the same material.

**Say you are not a lawyer, plainly, and more than once.** These documents get
read later, out of context, by people who did not commission them. The
disclaimer belongs at the top and at the bottom, not buried.

**Record the answer even when it is "no".** A researched "no, and here is
exactly why" is worth as much as a yes, because it stops the question being
re-opened from scratch every year.

**Do not edit a finding to make it look better later.** Correct an outright
factual error, with a dated note saying what was corrected. Everything else goes
in a new file.

## What belongs here, and what does not

Findings answer *may we?* and *what is actually true out there?*. They are
research about the world outside the repository.

They are not design documents, which answer *how shall we build it?* and live in
`docs/design/`. They are not public stances, which answer *what do we tell
people?* and live in `docs/reference/` proper, such as
[`media-stance.md`](../media-stance.md). A finding usually comes first and feeds
the other two: research the ground, then decide what to build, then write down
what we will say about it.

## Index

- [`2026-09-19-video-codec-licensing.md`](2026-09-19-video-codec-licensing.md),
  whether a free, open-source, donation-funded project can lawfully play H.264
  video and AAC audio. Covers the Cisco OpenH264 grant, remaining patent expiry
  dates, calling the operating system's own decoders, Via LA's published rates,
  and what other free projects did.
- [`2026-09-25-site-embed-terms.md`](2026-09-25-site-embed-terms.md),
  whether the 34 sites awaiting review in `data/web/sites.json` allow the
  readable web to fetch, reformat and show their pages. One allowed, 21
  conditional (mostly attribution), seven forbidden as written, four silent,
  one gone. Evidence for the person who records each site's `embed.status`.
- [`2026-09-25-permission-routes-and-launchers.md`](2026-09-25-permission-routes-and-launchers.md),
  where to ask each site that forbids the reader for permission (GOG,
  Examine, Coursera, Discord, Project Gutenberg, Khan Academy, Instructables,
  Element, iFixit), and whether HumanityOS could act as a game launcher
  (GOG and Steam: contacts, APIs, affiliate programme, Playnite and Heroic).
- [`2026-09-25-container-materials-and-reuse.md`](2026-09-25-container-materials-and-reuse.md),
  which container materials and linings can hold which contents, and which can
  go back to food or drinking water after holding something else (FDA Food
  Code, the Pasteurized Milk Ordinance, Codex previous-cargo lists, USDA dairy
  equipment rules). The data basis for realistic containers in the game.
- [`2026-09-26-crop-daily-light-integrals.md`](2026-09-26-crop-daily-light-integrals.md),
  how much light each of the home's 63 crops needs a day (minimum, target and
  saturation daily light integral, mol/m2/day) and which flower by day length,
  from Purdue, Cornell, Michigan State, NASA and peer-reviewed horticulture;
  27 sourced, 35 not found (listed), fungi not applicable. The data basis for
  each crop's own light need in the game.
- [`2026-09-27-wifi-and-plants.md`](2026-09-27-wifi-and-plants.md),
  whether a household Wi-Fi router harms plants: the peer-reviewed studies
  (positive and null), their exposures against a real router's in the same
  units, the quality grading of the field, and the 2013 Danish cress project.
  The evidence base for deciding the game's v0.620 Wi-Fi crop harm; the
  operator chose removal on 2026-09-27 and the harm was taken out that day.
- [`2026-09-27-electroculture-copper-coils.md`](2026-09-27-electroculture-copper-coils.md),
  whether copper coils and antennas, applied electricity or lightning make crops
  grow better: the 2025 controlled test of passive coils (no effect), the USDA
  1926 bulletin and the UK Electro-Culture Committee (1918 to 1936, closed as
  unreliable), modern seedling-stage stimulation results, and how much nitrogen
  lightning actually fixes. Cut short by the session limit; unread sources
  listed. Options for the game set out, not chosen.
- [`2026-10-03-food-land-and-transport-speeds.md`](2026-10-03-food-land-and-transport-speeds.md),
  how much growing area one person needs for a year's food (biointensive
  beds, conventional farming, lamp-lit chambers from NASA, Lunar Palace and
  MELiSSA) and how fast goods and people really move (lifts, mine hoists,
  conveyors, pneumatic tubes, mobile robots, rail, maglev), with handling
  times. The project's 700 to 1,000 m2 per person has no source; about 232
  to 372 m2 for sun-lit beds and 50 to 65 m2 under lamps do. Checks every
  rail and logistics speed in `data/transportation.ron` (the posted road
  limits were not researched): the space elevator climb and the
  slurry pipe are above the sources; the AGV and tube rows are not.
- [`2026-10-04-pipe-marking-standards.md`](2026-10-04-pipe-marking-standards.md),
  whether real standards exist for marking pipes (colours, bands, labels,
  arrows) or the game must invent its own: ASME A13.1, ISO 14726 (ships),
  ISO 20560-1, BS 1710, DIN 2403, MIL-STD-101C and MIL-STD-1247D, and NASA
  and ISS practice. They exist; all of them mark the content, none the pipe's
  material; the same colour means different things in different schemes, so
  most of them also ask for the content's name in words (BS 1710 allows
  colour alone; ISO 14726's layout clause was not read). Recommends ISO 14726
  colours aboard the ship with ISO 20560-1's labels, and real material shown
  between the markers.
- [`2026-10-04-sponsor-a-can-tax-status.md`](2026-10-04-sponsor-a-can-tax-status.md),
  whether the Donate page can say a donation to Sponsor-a-Can is tax-deductible:
  the IRS exempt-organization extract lists EIN 93-1624890 as a 501(c)(3) with
  "Contributions are deductible" (ruling April 2026), matching its own site;
  deducting still depends on the donor (Publication 526). A gift to the
  maintainer directly is not deductible.
- [`2026-10-04-portable-unvented-heaters-washington.md`](2026-10-04-portable-unvented-heaters-
  washington.md), whether a Washington household may heat with a portable kerosene or propane heater
  indoors, read from the state's fire code as adopted. (Listed 2026-12-17 from its own title.)
- [`2026-10-09-outside-help-lines.md`](2026-10-09-outside-help-lines.md),
  where the report dialog sends someone outside the app when a child, or
  anyone, is in danger: the emergency number and the official body for
  reporting online child sexual exploitation in 18 countries, each quoted from
  the government's or the body's own page, with INHOPE's member directory as
  the fallback. The data is `data/safety/outside_help.json`, which has the emergency
  numbers of five more places from `2026-12-23-emergency-and-crisis-lines.md`, of 14 more from
  `2026-12-25-emergency-numbers-spanish-speaking-countries.md` and of 15 more from
  `2026-12-28-emergency-numbers-22-countries-and-a-second-look.md`. Canada is not in
  INHOPE's directory; Mexico, the Philippines and Nigeria have INHOPE-member
  hotlines but no confirmed government line.
- [`2026-10-10-report-duties-child-abuse-material.md`](2026-10-10-report-duties-child-abuse-material.md),
  what a server operator must do, and must not do, when a report says child
  sexual abuse material may be involved: the US provider duty to report to
  NCMEC's CyberTipline and preserve for one year (18 U.S.C. 2258A, as amended
  by the 2024 REPORT Act), the limited liability in 2258B, the offences that
  make viewing or passing on material a crime, and in brief the UK's NCA
  reporting duty (in force 7 April 2026) and the EU Digital Services Act.
  Whether a volunteer running a small server counts as a "provider" is not
  answered by any official source. Ends with what this means for the report
  flow, including three gaps seen in the code.
- [`2026-10-10-childrens-online-safety-rules.md`](2026-10-10-childrens-online-safety-rules.md),
  whether the protected setup (a parent's PIN lock on safety settings) is
  allowed and what it may be called, under US COPPA (with the 2025 rule) and
  the FTC Act, US state laws in brief, the UK Children's code and Online Safety
  Act, and the EU Digital Services Act and GDPR. Nothing read forbids the
  setup; nothing supports "kid safe", "child safe" or "compliant". Gives five
  sentences the project may use, the words to avoid and why, and finds the web
  chat's "18 years or older" line at odds with a setup for children (the
  operator's decision). Whether COPPA reaches a free, donation-funded app at
  all is not answered by any source.
- [`2026-10-10-california-ab-1043-age-signals.md`](2026-10-10-california-ab-1043-age-signals.md),
  whether California's Digital Age Assurance Act (AB 1043, rewritten by AB 1856
  in September 2026; both in force 1 January 2027) makes the desktop app ask
  the operating system for an age signal. Only a "developer" with an app in a
  "covered application store" must ask, and anyone not required to ask must
  not (1798.501(e)). The project's website is not such a store; whether GitHub
  Releases is one, no source answers. A listing on Flathub, Snap, WinGet,
  Homebrew or F-Droid would very likely bring the app inside. Supersedes the
  AB 1043 bullet of the children's online-safety finding of the same day.
- [`2026-10-12-media-item-licences.md`](2026-10-12-media-item-licences.md),
  which licence a Media item should carry by default, and what a server needs
  from its uploaders. "All rights reserved" is what the law gives anyway and
  can be loosened later; a Creative Commons licence or CC0 cannot be taken back
  for copies already taken. Each server needs its own limited hosting licence
  from each uploader, separate from the item's public licence, and no
  HumanityOS server has such terms yet. NonCommercial is unclear for a
  donation-funded project, and NC or all-rights-reserved items cannot go into
  the CC0 game as they stand. DMCA safe harbour needs a registered agent.
- [`2026-10-12-project-entity-and-succession.md`](2026-10-12-project-entity-and-succession.md),
  what legal home lets the project (domains, servers, donations, permissions)
  outlive its founder and stay free, and how its DMCA registration can avoid a
  home address. Compares a nonprofit corporation with 501(c)(3) status
  (Washington needs three directors once public-charity status is sought), an
  unincorporated association, fiscal sponsors (SPI 5%, OSC 10%, SFC requires an
  OSI licence and CC0 is not one, HCB is teen-only, OCF closed in 2024), an LLC
  and a will. Notes in general terms that pay, personal donations and project
  money in a person's own name can count against means-tested benefits, while
  money a fiscal sponsor holds generally does not. A DMCA service provider
  must publish a street address; a post office box needs a waiver for a
  demonstrable threat; no source addresses registered-agent or virtual-office
  addresses. Recommends a will and account successors now, a fiscal sponsor
  next.
- [`2026-10-13-game-stores-and-a-games-library.md`](2026-10-13-game-stores-and-a-games-library.md),
  whether a Games library in the desktop app may list every installed game
  (Steam, Epic, GOG, and games from anywhere else such as Dwarf Fortress
  Classic) and start them while the stores keep downloads and updates. No
  store's terms mention third-party launchers, their launch links or their
  local library files; Valve documents `steam://run/<appid>`, Epic documents
  `com.epicgames.launcher://apps/...?action=launch`, and GOG says its games
  need no launcher. Steam bars "non-human-controlled" automation of its client
  and games, so every action should follow a person's click; SteamCMD is
  documented for dedicated servers and no Valve page lets another program use
  it for games. GOG's rule 11.1(e) could be read to reach any program that
  touches a GOG game. Playnite's documentation as prior art. Extends the
  2026-09-25 launcher finding.
- [`2026-10-17-windows-media-foundation-decoders.md`](2026-10-17-windows-media-foundation-decoders.md),
  whether the desktop app can play an ordinary MP4 (H.264 video, AAC sound) by
  asking Windows. Windows 7 and later carry both decoders in Media Foundation
  for any desktop application, H.264 falling back to software without suitable
  graphics hardware, so the September finding's missing sound was the browser
  engine's limit, not Windows'. Not covered: Windows N editions (need the Media
  Feature Pack), H.265 (a Store extension), macOS and Linux. Extends the
  2026-09-19 codec finding; the legal reading is unchanged.
- [`2026-10-17-platform-video-decoders.md`](2026-10-17-platform-video-decoders.md),
  what macOS, iOS and iPadOS, Android and Linux give an app, with nothing
  installed, to play an ordinary MP4 (H.264 and AAC) and H.265. Apple systems
  carry all three (H.265 since iOS 11 and macOS 10.13), through AVFoundation;
  the Android 17 CDD makes H.264, H.265 and AAC decoding a MUST on every
  compatible phone and tablet, reached through MediaCodec. Linux promises
  nothing: Fedora takes H.264 from Cisco's OpenH264 after its first update and
  switched H.264 and H.265 off in its graphics drivers in 2022; Ubuntu leaves
  them on in Mesa but puts the software decoders behind an installer tick-box;
  Flatpak's 25.08 runtime brings them in an extension. Cisco's README and
  release notes disagree on whether OpenH264 decodes Main and High Profile.
  Apple's macOS licence carries the pool's consumer notice. Extends the Windows
  finding of the same day; the legal reading is unchanged.
- [`2026-10-19-games-page-art-stats-and-links.md`](2026-10-19-games-page-art-stats-and-links.md),
  what the desktop Games page may show beyond starting games. Artwork: show the
  covers Steam's own client already cached on the computer, read in place, to
  that person only, never copied, uploaded or shown to other players; fetch none
  from store servers. Store names in plain words, no logos (Valve conveys no right
  to its logo, Epic forbids altering its marks, GOG publishes no rules). Steam's
  local playtime, screenshots and Workshop lists are unaddressed by its terms and
  read-only is the reading (achievements too, by the session's own call); not GOG
  GALAXY's database. Links out on a click only; no metadata fetched by default,
  Wikidata (CC0) if ever. Extends the 2026-10-13 finding.
- [`2026-10-19-tools-page-install-launch-and-icons.md`](2026-10-19-tools-page-install-launch-and-icons.md),
  whether the desktop Tools page may find installed programs, install them through
  winget on a click, start them, and show their icons. The Uninstall and App Paths
  keys are documented for installers and read by Microsoft's own scripts, and
  nothing read forbids another program reading them (per-user, 32-bit and Store
  installs each need their own look). winget and its repository are MIT; Microsoft welcomes other package
  managers; the accept switches skip a prompt meant for the person, the COM
  interface accepts by default, and most packages carry no agreement while
  installers run silently, so the page must show each licence and get the
  person's own "I agree" (Berman, 9th Cir. 2022). DaVinci Resolve, Aseprite and
  Ardour are not in winget; Resolve needs Blackmagic's registration form; the
  catalog mislabels Paint.NET, Aseprite and VS Code. An Install button may make
  the page a California "covered application store" from 2027 (open). Show
  each installed program's own icon in place and ship no logos (OBS forbids
  its logo without authorization, Blackmagic publishes no rules). Projects
  and Microsoft say: get software from its maker, never from an advert.
- [`2026-10-20-stove-combustion-air.md`](2026-10-20-stove-combustion-air.md),
  where a wood stove in a tight home should get the air its fire burns. The US
  manufactured-home standard (24 CFR 3280.709(g)) admits a solid-fuel stove only
  with a combustion air inlet leading outside air straight into the fire
  chamber; the Drolet Escape 1800's manuals (2019 and 2024) require its fresh
  air kit in a mobile home (kit AC01211 for the model on legs, AC01316 in the
  older manual) and prefer room air in an ordinary house; EPA's archived Burn
  Wise says nothing on it; NFPA 211 not read. The basis for the game's stove
  taking its fire's air from outside the home through its kit.
- [`2026-10-20-stairs-guards-and-headroom.md`](2026-10-20-stairs-guards-and-headroom.md),
  what a private home's inside stair, its guards and its ceilings must meet: the
  2021 IRC (read through Washington's republished amendments, the Stairway
  Manufacturers' Association's licensed reproduction and city handouts, because
  the ICC's reader serves scripts a captcha), England's Approved Document K 2013,
  Approved Document M volume 1 and the space standard, and OSHA for work
  platforms. Riser at most 196 mm (IRC) or 220 mm (AD K), tread at least 254 mm,
  headroom 2032 mm, a guard over a 600 mm drop (AD K; IRC 762 mm), guards 914 mm
  tall, a 100 mm sphere, ceilings 7 ft; England's 2.3 m ceiling is a planning
  standard, not a building regulation. The game's staircase broke the IRC riser
  limit and every rail rule; a 3.0 m storey needs 16 risers. The 2024 IRC
  renumbered the stair sections to R318 (its text not read).
- [`2026-10-21-mpc-orbit-data.md`](2026-10-21-mpc-orbit-data.md),
  whether the project may ship a file of about 20,000 asteroid orbits derived
  from the Minor Planet Center's MPCORB to draw the belts on the Maps page.
  Yes, on the three conditions the MPCORB header itself sets for software: ship
  the header (a separate file is fine), attribute the MPC, say where updated
  copies are. The MPC's website policy, read the same day, says data files are
  copyrighted and "may be redistributed as long as the source for the data is
  clearly specified"; that page was reworded between 25 September and 21 October
  2026, and a new nested line could be read more broadly (the finding reads it
  as about circulars). JPL's small-body API gives only a citation request, and
  Lowell's astorb was down. Two open points, one message to the MPC settles both.
- [`2026-10-25-open-source-ecology.md`](2026-10-25-open-source-ecology.md), whether HumanityOS may
  use Open Source Ecology's machine blueprints and documentation, and how. (Listed 2026-12-17 from
  its own title.)
- [`2026-10-25-licence-options.md`](2026-10-25-licence-options.md), HumanityOS's licence: public
  domain, copyleft for the code and the Library, or a middle way. Written for the community vote the
  operator asked for that day. (Listed 2026-12-17 from its own title.)
- [`2026-10-30-quest-chain-facts-review.md`](2026-10-30-quest-chain-facts-review.md),
  the refutation pass over the 61 survival facts in `docs/design/quest-chains.md` section 3 (water,
  food, warmth, air, hygiene, first aid, sleep), each re-read against its primary source (CDC, EPA,
  NASA, FDA, MedlinePlus, NCHFP, extension services, the Red Cross, the NHS). 38 confirmed, 19
  corrected, 1 refuted in part (distillation does not remove chemicals that boil with the water),
  3 unconfirmed (a solar still's yield, WHO's excreta guidelines, the crop gas figures). Sand filters
  take out viruses in the lab, not in typical use; bleach doubles for cloudy water; a burn cools for
  20 minutes; NASA's 2022 life support baseline supersedes the 2018 one.
- [`2026-10-30-wip-warning-and-liability.md`](2026-10-30-wip-warning-and-liability.md),
  what an unfinished-software warning on every page can and cannot do. The licence (CC0 1.0)
  already disclaims warranties "as-is" but has no clause limiting liability; the AGPL and CC BY-SA
  in the licence vote have one, each yielding to the law. A warning makes the risk obvious, and
  every law read weighs warnings (the EU Product Liability Directive's presentation and
  instructions, Washington's product liability act's adequate warnings, its sales law's "as is").
  No warning makes anyone immune: where the UK's Unfair Contract Terms Act 1977 s.2(1) or the
  Consumer Rights Act 2015 s.65 apply, liability for death or personal injury from negligence
  cannot be excluded by any notice, and the EU directive (Article 15) and the UK's 1987 Act (s.7)
  forbid limiting their liability. Several of these may not reach a free, donation-funded,
  open-source project (the directive leaves out free software supplied outside a commercial
  activity; the UK rules bind a business or trader; Washington's warranties need a sale for a
  price), and no text read settles that. Ends with the warning's words. Not legal advice; a lawyer
  should read it before 1.0.
- [`2026-11-01-pipe-and-cable-routing-rules.md`](2026-11-01-pipe-and-cable-routing-rules.md),
  the "to code" numbers for laying pipe, hose and cable: bend radii (the Copper Development
  Association's copper table, the PEX guide's six times the diameter, PVC and CPVC by fittings
  only, hose, gas tubing, NM-B and THHN data sheets, data and fibre, EMT benders, shipboard and
  aircraft cable), support spacing (24 CFR 3280, the DoD's guide specifications, IPC and UPC 2009,
  46 CFR, FAA, NASA), separation (communications 2 in from power under OSHA, nothing foreign over a
  panel, no piping over switchboards, no shared holes or supports, hot pipes, wiring above fluid
  lines), drain slope and through-wall rules. The NEC, the 2024 plumbing codes and the sold
  standards were not read; no general cable-to-water-pipe distance was found. The data basis for
  `docs/design/spline-routing.md`.
- [`2026-11-01-manual-door-releases.md`](2026-11-01-manual-door-releases.md),
  how a powered door, exit or hatch must open by hand when its power fails: passenger rail (49 CFR
  238.112: no tool, both sides, a cover removable without a tool, luminescent marking), aircraft
  (14 CFR 25.809 to 25.813), buses (FMVSS 217), ships (46 CFR 170.250's power and hand gear,
  174.100, 116.435 and 116.500, the UK MCA), NASA's hatches (NASA-STD-3001 Vol. 2 Rev F), and lifts,
  the exception (keys for trained people only, power off first; California bans the device). The
  basis for the emergency release panel in `docs/design/spline-routing.md`, section 13.
- [`2026-11-03-mp4-container.md`](2026-11-03-mp4-container.md),
  whether the desktop app may read the MP4 container itself (ISO/IEC 14496-12 and 14496-14) to
  play the AV1 video inside it (BUG-228). Probably yes: no pool (Via LA, Access Advance, Sisvel)
  lists a file-format programme, the MPEG-4 Systems pool that once reached the first MP4 format
  stopped licensing by 2011, and the two base-format patents tied to it expired in 2018; AOMedia's
  AV1-in-ISOBMFF binding is a Final Deliverable under its royalty-free terms. Open: the 2026 edition
  says patents were declared, and ISO's database refuses automated reading. The Rust readers'
  licences (`mp4-atom` MIT OR Apache-2.0). Extends the 2026-09-19 codec finding.
- [`2026-11-06-social-platform-apis.md`](2026-11-06-social-platform-apis.md),
  whether a free, open-source desktop app, holding each person's sign-in on their own device, may
  post for them to Mastodon, Bluesky, X, Threads, Facebook, Instagram, YouTube, Reddit, LinkedIn,
  Discord, Telegram, Rumble and Patreon, read their replies, mentions and DMs, and draft with AI;
  whether each platform's DMs are end-to-end encrypted and what it hands to legal process; and the
  laws on labelling AI-written posts. Mastodon and Bluesky fit fully (free, no review, a sign-in a
  public app can do alone); X is paid per call ($0.20 a post with a link); LinkedIn bars automated
  posting and closes reading; Discord forbids acting as the person and credentials in open source;
  Telegram forbids public credentials and using its data to deploy AI; Threads, Facebook Pages and
  Instagram need review, business verification and the app secret; no app can post to a personal
  Facebook profile; Reddit closed new access on 31 October 2026; YouTube, Rumble and Patreon have no
  community-post or message API. Only X Chat, Telegram Secret Chats and personal Messenger chats are
  end-to-end encrypted. The EU AI Act's Article 50 has applied since 2 August 2026 (its review
  exception needs a substantive review and a named responsible person; whether the project is a
  "provider" is open); California's bot law and the FTC do not require the label. The basis for
  `docs/design/outbox-and-inbox.md`. Extends the 2026-09-25 permission-routes finding (Discord).
- [`2026-11-06-music-sources.md`](2026-11-06-music-sources.md),
  which routes can give the CC0 app music anyone may redistribute, and what the research says about
  A = 432 Hz, "healing" frequencies, relaxing music and brown noise. Sample libraries: VSCO 2 CE,
  VCSL, Karoryfer's free libraries and FreePats' Upright Piano KW are CC0 (ship and render freely),
  the Fluid soundfont MIT, Salamander CC BY 3.0; no CC0 choir exists; Sonatina (Sampling Plus,
  retired 2011), the Philharmonia samples (never "as samples or as a sampler instrument"), Virtual
  Playing Orchestra and No Budget Orchestra cannot ship in the app. Models: MusicGen weights CC
  BY-NC, Stable Audio Open capped at USD 1 million revenue and weak at music, Magenta RealTime
  Apache 2.0 with CC BY 4.0 weights and no claim on outputs but a GPU cost. Suno Free and Basic are
  personal and non-commercial only; Udio's terms could not be read; the Copyright Office does not
  protect material whose expressive elements an AI determined, which leaves CC0 working and CC BY
  binding nothing. Contributors: CC0. Health: a few small, mixed 432 Hz trials, mostly one group,
  no systematic review; no human trial of solfeggio frequencies against other music; brown noise
  unstudied for attention, continuous noise "very low" evidence for sleep. The basis for
  `docs/design/music.md`.
- [`2026-11-06-space-program-sources.md`](2026-11-06-space-program-sources.md),
  where the mothership's space program gets its area per person for every kind of space. NASA
  SP-413 (1977) sized its 10,000-person settlement exactly this way: 47 m2 of projected area a
  person for the community and 20 m2 for agriculture, from a table of space uses (homes 49 m2 of
  floor on four storeys, open space 10, transportation 12, a quarter of a car city's, storage 5,
  and the rest), all quoted; circulation inside buildings adds 40 to 60% (GSA, 2012); farm area from
  the 2026-10-03 finding. No sourced floor area for hangars, a bridge, reactor halls or heavy
  industry: the program marks those Proposals. The basis for `data/ship/space_program.toml`.
- [`2026-11-06-noise-and-sleep.md`](2026-11-06-noise-and-sleep.md),
  how quiet a home must be and the other crew-health factors a ship's layout decides. WHO: 30 dB
  inside a bedroom at night with events under 45 dB, 35 dB indoors by day (1999, kept valid in
  2018), 40 dB outside at night (2009), lower for low-frequency noise; NASA: NC-40 in sleep areas,
  events at most 10 dB over background; a closed shell takes off about 25 dB, England asks 45 dB
  between flats. Light: 250 lux melanopic EDI by day, 10 in the evening, 1 at night (Brown 2022).
  Green space of 0.5 to 1 ha within 300 m (WHO 2017), the 3-30-300 rule, WHO crowding and
  accessibility recommendations (2018) and air quality levels (2021). The basis for the master
  plan's crew-health rules.
- [`2026-11-06-steel-pan-and-deep-drums.md`](2026-11-06-steel-pan-and-deep-drums.md), which
  recordings of a steel pan and deep drums could ship in the free instrument library. (Listed
  2026-12-17 from its own title.)
- [`2026-11-07-take-two-discord-subpoena.md`](2026-11-07-take-two-discord-subpoena.md),
  what the Grand Theft Auto VI leak subpoenas of August 2026 asked Discord and Microsoft for, read
  from the court filings (S.D.N.Y. 1:26-mc-422 and 1:26-mc-421) and the companies' own posts. Take-Two
  asked under 17 U.S.C. 512(h), both were approved on 21 August 2026 (Judge Rochon's Microsoft order
  read; the Discord order is a scanned page, its grant in Take-Two's words), and the Discord subpoena
  asked for message logs, IP access logs, emails, phone numbers, linked accounts and device
  identifiers of every member of three communities since 1 June 2026. No filing gives a number (the
  "~100k" came from a commentator; the largest server has 117,129 members by Discord's count on 7
  November 2026), no real names were asked for, and nothing public shows either company handed
  anything over (Discord said on 24 August it had not yet been served). Corrects the opening story
  of `docs/outreach/how_your_privacy_is_built.md`.
- [`2026-11-07-community-size.md`](2026-11-07-community-size.md),
  whether about 500 people is "the upper limit for one massive group to work together", as the
  operator had heard. In Dunbar's layers 500 is the circle of acquaintances, not the group that
  works together (about 150, where Hutterite colonies split at a mean of 166 and Alpine commons
  held 140 to 176 for six centuries); 500 is also where communities in the record start to need a
  formal structure (kibbutzim near 468, campsites near 500, mega-bands near 567). The 2021
  critique (intervals of 4 to 520) and Dunbar's reply, both quoted. Recommends 500 as a sector's
  cap with homes of 5, clusters of 15, blocks of 50 and three neighbourhoods of about 150 inside
  it. The basis for the master plan's 500-person sector.
- [`2026-11-07-drum-limits.md`](2026-11-07-drum-limits.md),
  how big, how long and how steep a 1 g spinning drum can be. Hoop stress is density x g x radius
  (Jensen 2024): steel drums top out near 4.5 km radius, aramid and carbon composites at tens of
  kilometres; a free cylinder spins stably only up to 1.3 radii long (Globus et al. 2007, via
  Jensen), so Kalpana One's 250 m radius was cut to 325 m and Drum 1's 2 km is 8 radii; the main
  belt is about 4 x 10^-4 Earth masses (Pitjeva and Pitjev 2018); the ADA lets a walkway slope 1 in
  20 before it is a ramp. The basis for the master plan's scale study and the lean.
- [`2026-11-07-privacy-notice.md`](2026-11-07-privacy-notice.md),
  what a privacy notice for united-humanity.us must say, and which laws reach a free,
  non-commercial project run by one person in Washington State: the EU GDPR probably not (no
  targeting; the EDPB's own Example 16), though being free is no exit and an EU representative
  would follow if it did; the UK GDPR the same, with the new right to complain to the controller
  (s.164A, 19 June 2026); the CCPA no; CalOPPA unclear on "commercial"; Washington's My Health My
  Data Act no while no health data reaches the server (checked in the code); COPPA only if
  commercial and child-directed or on actual knowledge. No consent banner, age gate or request
  form is required as things stand. The basis for the /privacy page.
- [`2026-11-08-motionbricks.md`](2026-11-08-motionbricks.md),
  whether HumanityOS may use NVIDIA's MotionBricks (SIGGRAPH 2026): its code is Apache-2.0 (port it
  with the notices; no NOTICE file; one MIT file); its weights are under the NVIDIA Open Model
  Agreement (2 April 2026): free to ship, fetch, modify and run on any hardware, outputs unclaimed,
  no use limits, but no patent licence, ended by a copyright or patent suit about the model or its
  output, not OSI-approved, and released without training code or data, so whether it meets the
  open-source-only rule is the operator's call; the 380 MB FP16 model was trained on Bones RP1 under
  a negotiated licence nobody can read; the bundled sample clips are evaluation-only; TensorRT is not
  required (ONNX Runtime's CPU path is documented). The method is free of copyright (17 U.S.C.
  102(b)) but the field has active Electronic Arts patents (US12582906B2 on transformer
  inbetweening, two on motion matching variants). Open motion data: CMU, ACCAD (CC BY 3.0) and
  100STYLE (CC BY 4.0) usable; LAFAN1, AMASS, SFU, Bandai Namco, AI4Animation and BONES-SEED (bars
  generative motion models) not; MakeHuman bodies and Quaternius clips CC0. The basis for
  `docs/design/character-animation.md`.
- [`2026-11-08-nvidia-simready-assets.md`](2026-11-08-nvidia-simready-assets.md),
  whether NVIDIA's SimReady Assets (2,677 real-scale 3D objects with physics data, on Hugging Face)
  may be converted from USD to glTF, changed and shipped in the game. Yes under CC BY 4.0: every
  asset's own packaging file says "CC-BY-4.0" and every one carries the licence text (all checked);
  format conversion alone is a "technical modification", real changes are an adaptation and need a
  "modified" note; no gate, NOTICE or NVIDIA terms beyond the licence; credit NVIDIA with the
  licence and dataset links (no wording requested), on the Credits page and in each asset's folder.
  The MDL shader files carry NVIDIA's BSD-style licence and need not ship; no one's marks are
  licensed, and two assets are named after trademarked products (WD-40, Rubik's Cube), so leave them
  out; textures were not looked at, so each chosen asset's colour map needs a look for printed
  brands. The assets stay CC BY inside the CC0 project.
- [`2026-11-08-paradee-tts.md`](2026-11-08-paradee-tts.md),
  whether Paradee 1.2 (an 8.5 MB English text-to-speech model) may ship in the app and on the
  website for Library read-aloud and a ship-computer voice. Yes under Apache 2.0 for the code and
  weights, with the licence text beside the files; no NOTICE file exists. eSpeak NG (GPL-3.0) is not
  in the model and can be left out cleanly, but it enters through Paradee's Python helper and through
  kokoro-js's browser phonemizer, which carries a compiled eSpeak NG under an Apache label; without a
  fallback, misaki 0.9.4 drops unknown words silently. Unclear: misaki's dictionaries (the silver ones
  are eSpeak output) and the voices' origin (Kokoro trained partly on closed providers' synthetic
  speech; `am_puck` and `bm_fable` share names with Google and OpenAI voices; no consent record), and
  whether StyleTTS 2's "tell listeners it is synthesized" condition reaches it. Recommends read-aloud
  now with a "computer voice" label, the ship-computer voice held for a voice with written consent.
- [`2026-11-08-spark-x2-6-small-model.md`](2026-11-08-spark-x2-6-small-model.md),
  whether Spark-X2.6-1.7B (a 1.77 GB small language model) may be bundled or fetched for local NPC
  dialogue and an on-device helper. Yes: Apache 2.0 on every card, the `LICENSE` file present and
  identical in the post-trained, base and GGUF repositories ("Copyright 2026 XHToken"), no NOTICE,
  no outside base model, no dataset named, no acceptable-use policy and no claim over outputs, so
  nothing binds players. Unclear: the publisher ("SparkLLM", unverified, Singapore on GitHub, its
  site unreadable) is called an iFlytek subsidiary only by third parties, and iFlytek is on the US
  Entity List (since 2019, for its part in surveillance of Uighurs), which governs exports to it, not
  using its open model. Recommends GGUF through llama.cpp only, served from the project's own release
  assets, an "AI" label, and settling who the publisher is before it becomes the default.
- [`2026-11-08-ministral-3-3b.md`](2026-11-08-ministral-3-3b.md),
  whether Ministral 3 3B Instruct 2512 (Mistral AI) may be served as a GGUF for speaking NPCs and the
  helper. Yes: Apache 2.0 on the instruct, base and GGUF cards, the launch post and the paper; every
  ancestor is Mistral's own (Mistral Small 3.1, Apache 2.0; instruction tuning distilled from Mistral
  Medium 3); Mistral's Usage Policy excludes "our open-source AI models"; one italic sentence under
  the licence restates the law. No LICENSE or NOTICE file; training data undisclosed. The vision
  encoder is a separate `mmproj` file and need not ship (text model 2.15 GB); the repository's system
  prompt makes the model say it powers "Le Chat", so the project writes its own.
- [`2026-11-08-granite-4-0-1b.md`](2026-11-08-granite-4-0-1b.md),
  whether IBM's Granite 4.0 1B may be served as the low-memory NPC brain. Yes: Apache 2.0 on every
  card and as the unaltered `LICENSE` in IBM's GitHub repository; the base is IBM's own, trained from
  scratch; IBM's disclosure (30 March 2026) lists 131 pre-training and 115 post-training datasets,
  none marked as user data, but no licence per dataset. A sentence on IBM's Granite page (in its
  watsonx indemnity section) forbids using Granite to infringe copyright, which is not in the licence;
  IBM's Responsible Use Guide link redirected and could not be read. IBM's own Q4_K_M GGUF, 1.02 GB.
- [`2026-11-08-gemma-4-e2b-e4b.md`](2026-11-08-gemma-4-e2b-e4b.md),
  whether Gemma 4 E2B and E4B are plain Apache 2.0 now. Confirmed: the cards link Google's "Gemma 4
  license" page, which is the unaltered Apache text (1 April 2026); the Gemma Terms of Use, revised
  the same day, open "For Gemma 4 terms, see the Gemma 4 license" and list no Gemma 4 model; the 2024
  Prohibited Use Policy attaches only through those Terms, so it does not reach Gemma 4 as written,
  though it still sits beside the licence in the docs menu. Google's own Q4_0 GGUFs keep the image
  and audio encoders in a separate `mmproj` file (E2B 3.35 GB, E4B 5.15 GB without it). Use "Gemma"
  only to say where the model came from.
- [`2026-11-08-pocket-tts.md`](2026-11-08-pocket-tts.md),
  whether Kyutai's Pocket TTS may voice NPCs and the helper. Yes under CC BY 4.0 (weights) and MIT
  (code), with attribution; the "Prohibited use" text is not part of the licence and must not be
  passed to players as one. Found what the scan could not: the January 2026 weights were trained on
  AMI, EARNINGS22, GigaSpeech, SPGISpeech, TED-LIUM, VoxPopuli, LibriHeavy and Emilia (88k hours),
  four of which carry non-commercial or research-only terms for their users; the current default
  English weights and the other languages have no published data list. Consent records quoted per
  voice set: the CC0 volunteer donations (terms of 26 June 2025 that foresee synthetic speech and
  allow withdrawal), Kyutai's own CC0 recordings, Alba MacKenna's CC BY 4.0 RPG characters,
  Voice-Zero, VCTK; the default voices "cosette" and "jean" are non-commercial and two others have
  no source. No licence requires a label, but Kyutai's text and the EU AI Act's deep-fake rule point
  to one. Recommends the ungated weights, documented voices only, a "computer voice" label, and a
  project-trained voice on documented data later.
- [`2026-11-08-audio-cpp.md`](2026-11-08-audio-cpp.md),
  whether audio.cpp (ShugoAI LLC) may be the runtime for Pocket TTS. Yes under Apache 2.0 with its
  vendored dependencies (ggml MIT, SentencePiece Apache 2.0 with BSD and MIT parts, cJSON, httplib,
  libyaml, LZ4's library, utf8proc), each notice shipped. eSpeak NG is compiled in only with
  `AUDIOCPP_STATIC_ESPEAK=ON` (default off), but every build carries a loader for an installed
  eSpeak, used by other models, never by Pocket TTS; a `custom` build of only `pocket_tts` leaves it
  unreachable and leaves out a model folder carrying Liquid AI's LFM licence. A GGUF conversion keeps
  the model's own licence (audio.cpp's table, Apache's "Object" form, CC BY 4.0 section 2(a)(4)).
- [`2026-11-08-food-data-sources.md`](2026-11-08-food-data-sources.md),
  which ingredient, nutrition, allergen, additive and food-safety sources may ship, and what a label
  reader must never claim. USDA FoodData Central and FoodKeeper are CC0, FDA's pages public domain
  (copies dated and linked). Allergen lists are law and differ: nine in the US (sesame since 1 January
  2023), fourteen in the EU, Canada's own; "may contain" is voluntary in the US, risk-assessed in the
  EU, and Codex adopted guidelines on 7 July 2026. Status is not risk: FDA proposed new GRAS oversight
  on 10 August 2026 and revoked Red No. 3 for food from 15 January 2027 while calling risk claims
  unsupported. Open Food Facts is ODbL (contents DbCL, photos CC BY-SA, "must not be used for medical
  purposes", one API call per real scan): runtime and opt-in only, with the same two obligations as
  OpenStreetMap if anything derived is ever published. EFSA, FAO/Codex and WHO/JECFA are facts only;
  the Canadian Nutrient File 2026 (OGL-Canada 2.0) and ANSES Ciqual (Licence Ouverte 2.0) are clear.
  FDA lists gluten-free information apps as not medical devices. OCR: PP-OCRv6 and Tesseract are
  Apache 2.0; Surya's weights are revenue-capped. The prototype's Yellow 5 line is refuted. The basis
  for `docs/design/ingredients-and-labels.md`.
- [`2026-11-08-whole-earth-map-data.md`](2026-11-08-whole-earth-map-data.md),
  which open data can draw the whole Earth in a CC0 game and what each licence obliges. OpenStreetMap:
  the rendered game is a Produced Work (a notice where drawn; for games the credits page or menu, with
  a short line in view), our processed tiles are a Derivative Database (ODbL, the licence inside each
  file, offered free), and tiles fetched on demand are still "Conveyed", so each pack carries its own
  notices; nothing permissive replaces OSM for roads, water and names (Overture's transportation, base
  and buildings themes are ODbL; Microsoft's roads are ODbL; GRIP4 says CC0 but is built partly from
  OSM). Keeping heights, seabed and land cover as independent layers, joined only at run time, keeps
  share-alike off them (the OSMF Horizontal Layers and Collective Database guidelines). Heights:
  Copernicus GLO-30 is free with a notice and a liability sentence that bind later users, and is a
  surface model (trees and roofs); NASADEM is CC0 but stops at 60 N; ETOPO 2022 is CC0 bare earth,
  though built partly from Copernicus and FABDEM; FABDEM is non-commercial; GEDTM30 (CC BY 4.0, 2026)
  is the only global 30 m bare-earth model found that any use may carry; GEBCO 2026 and USGS 3DEP are public
  domain; the AWS Terrain Tiles behind today's `.dem.bin` files carry two "All rights reserved"
  national sources. Microsoft's building footprints moved from ODbL to CDLA Permissive 2.0 on
  11 March 2026; Google's are CC BY 4.0 or ODbL; ESA WorldCover is CC BY 4.0; Natural Earth is public
  domain; Wikidata CC0. Two compliance gaps still open in the code: the ODbL offer is not in the
  release archive, and the in-world credit hides in the construction editor and showroom. One source
  recommended per layer. The basis for `docs/design/whole-earth-maps.md`.
- [`2026-11-08-character-assets.md`](2026-11-08-character-assets.md), the character body and clips:
  which files, under which licence, and where SOMA's joint names come from (character animation rung
  1). (Listed 2026-12-17 from its own title.)
- [`2026-11-09-model-runtime.md`](2026-11-09-model-runtime.md),
  how the app runs AI models when the runtime itself must be a separate, optional download. Compares
  llama.cpp and ggml (MIT; ggml joined Hugging Face on 20 February 2026), audio.cpp (Apache 2.0;
  carries its own modified copy of ggml), ONNX Runtime (MIT; DirectML "in sustained engineering") with
  the `ort` binding (a release candidate that downloads binaries from pyke's CDN by default), candle
  (no Vulkan), burn (widest Rust GPU reach, limited ONNX), tract (pure Rust, CPU and WebAssembly) and
  the engine's own wgpu path: licences quoted, publishers checked against the Entity List and the
  1260H list (none listed), hardware, Windows archive sizes, hosting. Model files are hostile input
  (thirteen llama.cpp advisories, four tract model-load advisories in 2026); a library in the app
  would run beside the person's unlocked keys; GitHub caps each release file under 2 GiB, so Gemma 4
  must be split. Recommends one AI engine program the project builds, downloaded separately, talking
  over pipes with no network: llama.cpp, audio.cpp with only Pocket TTS, and tract (ONNX Runtime as
  the fallback); a learned motion model stays on the wgpu path with its shaders in its pack. The basis
  for `docs/design/embeddable-ai.md`.
- [`2026-11-09-open-3d-sources-index.md`](2026-11-09-open-3d-sources-index.md),
  one table of the day's verdicts on the open model, material and HDRI sources the 2026-11-08 asset
  scan ranked, with their credit lines and conditions, the sources not researched, and six lessons
  that apply to every source (read `robots.txt` first; licences often live outside the files;
  credits chain; licences change; CC covers copyright only; NoAI is the one AI question).
- [`2026-11-09-poly-haven-and-ambientcg.md`](2026-11-09-poly-haven-and-ambientcg.md),
  whether Poly Haven's and ambientCG's models, textures and HDRIs may ship. Both CC0, no credit
  required (both ask for it). Poly Haven's API terms (changed 18 July 2026) bind only live-API use
  inside an app, never downloaded files; its website terms forbid scraping, so scripts use the API
  with a user agent naming our software; its descriptions, renders and logo are not CC0. ambientCG
  has no terms of service or API terms at all. CC0 clears no brand, sign or person shown in an asset.
- [`2026-11-09-gazebo-fuel-models.md`](2026-11-09-gazebo-fuel-models.md),
  how Gazebo Fuel models state their licence (a field in Fuel's API, never a file in the model; seven
  licences possible, CC0 and CC BY 4.0 usable), what CC BY models owe (per-model credit from
  `model.config`, whose Open Robotics `Oven` credits a Sketchfab original too), and that Fuel has no
  terms of service beyond copyright, deletion and data policies. Google's branded scans and two
  authorless CC0 models are left out.
- [`2026-11-09-amazon-berkeley-objects.md`](2026-11-09-amazon-berkeley-objects.md),
  Amazon Berkeley Objects' 3D models: CC BY 4.0 (the bucket's licence file is the legal code word for
  word), changed from CC BY-NC in 2023 as Amazon's registry entry says (its 2022 paper still says
  NC); credit "(c) Amazon.com" plus the dataset builders (six names in the README, ten on the index
  page). Real products with brands: the licence grants no marks and does not clear other makers'
  rights, so generic names only, textures checked; brands per model need the 83 MB listings metadata.
- [`2026-11-09-kenney-assets.md`](2026-11-09-kenney-assets.md),
  Kenney's game assets: CC0 by its support and Furniture Kit pages, attribution optional, logo
  reserved; the licence file inside downloads and the terms of service unread, because kenney.nl's
  `robots.txt` disallows AI agents (two pages were read before it was seen; recorded). The project
  ships 15 Furniture Kit models and Kenney audio without Kenney's own licence file.
- [`2026-11-09-sketchfab-cc-models.md`](2026-11-09-sketchfab-cc-models.md),
  Sketchfab's CC0 and CC BY models under its terms of 27 October 2026 (KitBash SF Operations LLC):
  the licence at download governs, downloads need a logged-in adult's account, Standard and Editorial
  models cannot ship in an open data folder. NoAI is a contract term of the platform, not part of the
  CC licence (Sketchfab says only the CC licence follows a model off the platform), but an AI-run
  conversion is plausibly "inputs to Generative AI Programs": avoid NoAI tags and statements. Per-model
  credit in Sketchfab's own pattern, and a seven-point checklist per pick.
- [`2026-11-09-reference-3d-collections.md`](2026-11-09-reference-3d-collections.md),
  NASA 3D Resources (US public domain by NASA's guidelines of 27 October 2026, credit NASA, insignia
  reserved; the repository's `meta.json` names NOSA 1.3 but includes no agreement, and per-model
  authorship is unrecorded), Khronos glTF Sample Assets (per model: 62 CC0, 45 CC BY 4.0, 9 not
  usable, logos never licensed) and Smithsonian Open Access (CC0 per record; its terms page refused
  automated reading).
- [`2026-11-12-music-genre-copyright.md`](2026-11-12-music-genre-copyright.md),
  what copyright protects in music (the composition, words included, and the sound recording) and
  what it leaves free (ideas and methods, scales, standard chord progressions, a genre's commonplace
  building blocks), so a genre in the live score may compose from a style's general characteristics
  but must never copy a band's recordings, melodies, lyrics, riffs or one song's distinctive
  combination of elements, nor use a band's name to suggest it approves. The basis for the electro
  swing genre in `docs/design/music.md` section 7a.
- [`2026-11-13-active-shielding.md`](2026-11-13-active-shielding.md),
  a negative finding: superconducting magnets (and electric or plasma fields) cannot replace or
  usefully thin the mothership drum's water shield. With their structure modelled they cut the
  cosmic-ray dose by about a fifth to two thirds (SR2S, Vuolo et al. 2016; MAARSS 2012;
  Hesse-Withbroe and Arquilla 2025), never the factor of about 100 the drum needs; they remove the
  solar-storm hazard (Musenich et al. 2018), which 10 m of water already does; a field adds less the
  thicker the passive shield (OLTARIS, Globus and Strout 2017); NASA SP-413 rejected them in 1977.
  ICNIRP's static-field limits (400 mT public, 0.5 mT for implants) quoted. The basis for keeping
  the passive shell in the master plan's 3.16.
- [`2026-11-13-pulleys-and-rigging.md`](2026-11-13-pulleys-and-rigging.md),
  the block and tackle's numbers for docs/design/pulleys.md: friction compounding per sheave
  (Crosby's line-pull ratios, the Army's 10 percent rule), rope strength by the square of the
  diameter (FM 5-125), sheave and block size rules (FM 5-125, the Navy's Steelworker manual), design
  factors (4 for fibre rope and blocks, 5 for running wire rope), how hard people pull, winch and
  chain hoist ratings. The truck winch maker's page and the eCFR refused automated reading.
- [`2026-11-13-pulling-force-by-age.md`](2026-11-13-pulling-force-by-age.md),
  a NEGATIVE finding: no readable primary source gives the force a person keeps up while pulling by
  age (an older adult, a child). The HSE's figures are by sex and the CCOHS's for one population,
  both safe-work limits, not capacities; the DTI's 2000 strength study measured maximum exertions
  and its original was not found. So the Pulleys mode adds no lighter pullers yet.
- [`2026-11-13-free-instrument-libraries.md`](2026-11-13-free-instrument-libraries.md),
  which free multi-sampled instrument libraries may ship in the app or its packs: Karoryfer's whole
  free catalogue is CC0 only from its releases of 2022-11-04 (CC BY 4.0 and one GPL 3 before),
  FreePats' CC0 banks, AKWF, LMMS assets, Virtuosity Drums and jSteelDrum version 2 ship anywhere;
  epic-choir (the first open choir of quality), TinySOL, Greg Sullivan's electric pianos (CC BY 4.0
  since 2026-10-21) and DrumGizmo's kits need credit; no drum-machine sample set may be redistributed;
  No Budget Orchestra is a mix of licences, not CC BY-SA. Freesound, kenney.nl and several sample
  sites refused automated reading.
- [`2026-11-13-slag.md`](2026-11-13-slag.md),
  what slag from asteroid ore is and what a ship can do with it: a magnesium silicate (about 55%
  silica, 35% magnesia, computed from Lodders 2021), not Earth's lime-rich slag (FHWA); 2.3 to 24 t
  per tonne of metal from stony ore, 10 to 15 kg from metallic (Ross 2001, Vernazza et al. 2016,
  Sanchez et al. 2021); Earth's uses (USGS 2017); the cement rule it fails (EN 197-1 via a 2025
  EPD) and the alkali route; cast basalt (NASA 1991); slag wool (NAIMA, NIST); meteoroid flux and
  crater depth (Grün via ESA SPENVIS, NASA 2006); the mass-driver reaction engine (O'Neill 1977,
  SP-428's powder rule); NASA SP-413's slag shield that ran out of slag; balance weights (Kalpana
  One, NASA TN D-6924); heat (Siemens Gamesa, CSIRO); soil and phosphorus filters; molten
  electrolysis at about 104 kWh per kg of oxygen (NASA 2026). The basis for docs/design/slag.md.
  USGS's newest slag chapters, Jarosewich 1990 and mdpi.com refused automated reading.
- [`2026-11-13-shared-house-room-sizes.md`](2026-11-13-shared-house-room-sizes.md),
  England's room sizes for the row houses: the space standard's whole-home areas, its bedroom
  minimums and the double-width rule (one double 2.75 m wide, the rest 2.55 m); a licensed shared
  house's sleeping rooms (6.51 and 10.22 m2, SI 2018/616); five or more sharers' bathroom, separate
  WC and basins (SI 2006/373, Schedule 3).
- [`2026-11-14-email-sending-rules-and-host-terms.md`](2026-11-14-email-sending-rules-and-host-terms.md),
  what Gmail, Yahoo and Outlook.com require of anyone sending to their people (SPF or DKIM, reverse
  DNS, complaints under 0.3%; DMARC and one-click unsubscribe above about 5,000 a day, Gmail
  counting one domain's mail together, permanently), that receiving alone is not governed by them,
  Spamhaus's PBL and SBL, and DreamHost's anti-spam terms (26 August 2026). Namecheap refused
  automated reading of every page, so its terms and any port 25 rule are unknown.
- [`2026-11-14-running-a-mail-service-law.md`](2026-11-14-running-a-mail-service-law.md),
  what US federal law, Washington law and the GDPR say about receiving and sending email for
  others: CAN-SPAM's "routine conveyance" exclusion, the Stored Communications Act's disclosure
  limits and warrant rule, the Wiretap Act's provider exception, the CSAM reporting duty on actual
  knowledge (18 U.S.C. 2258A), Section 230, Washington's breach notice (private signing keys and an
  email address with its password count as personal information) and GDPR Articles 3 and 32. Not
  legal advice; app.leg.wa.gov and EUR-Lex barred automated reading.
- [`2026-11-14-office-file-formats.md`](2026-11-14-office-file-formats.md),
  whether HumanityOS may read and write .docx, .xlsx, .pptx and OpenDocument files: Microsoft's
  Open Specification Promise (irrevocable, no signature, open-source and partial implementations
  included) covers ECMA-376, ISO/IEC 29500 and the [MS-DOCX], [MS-XLSX] and [MS-PPTX] extensions;
  ODF's committee is royalty-free and Sun's 2005 covenant covers every ODF version; other
  companies' patents and the newest editions are a lawyer's reading. ISO's pages could not be read.
- [`2026-11-14-app-distribution-costs.md`](2026-11-14-app-distribution-costs.md),
  what each platform holder charges, requires and shows: Windows (SmartScreen and Smart App Control,
  the free Microsoft Store route, SignPath Foundation's OSI-licence rule that CC0 fails, Artifact
  Signing and commercial certificates, the 460-day limit); macOS (99 USD, notarization, Sequoia's
  Privacy & Security step); iPhone and iPad (the free 7-day limit, the EU routes, the wallet rule,
  GitHub's free macOS runners); Android (sideloading, developer verification from 2027, Play's fee
  and 12-tester rule; F-Droid unreadable to Claude); Flathub's Generative AI policy; PWAs in stores.
- [`2026-11-14-licence-change.md`](2026-11-14-licence-change.md),
  the move from CC0 to plan B (the operator: "Let's do it."): the AGPL-3.0's section 13 duty on a
  changed server, its section 14 "or any later version" and why the project names it (no
  contributor agreement), the OSI's 2008 approval, what CC BY-SA 4.0 asks of an adaptation,
  Wikipedia's terms, CC0's irrevocable waiver (old releases stay public domain), no licence covering
  the name, copyleft reaching only human authorship, and the git history's authors (only the
  operator; Claude co-authors, whose outputs Anthropic assigns to the user). Not legal advice.
- [`2026-11-18-digital-public-goods.md`](2026-11-18-digital-public-goods.md),
  the Digital Public Goods Alliance's nine-indicator standard checked against HumanityOS: open
  licences (the instrument packs too), documentation, privacy, standards and the safety tools meet it;
  the gaps were a plain copyright line (added 2026-11-18) and a written content policy with its
  report-and-remove process; the authorised person submits.
- [`2026-11-19-nist-acvp-vectors.md`](2026-11-19-nist-acvp-vectors.md),
  whether NIST's official ML-KEM and ML-DSA test vectors (ACVP-Server, commit 975de31) may be kept
  in the repository: yes, keeping NIST's notice intact, saying what was changed and when, and
  acknowledging NIST; NIST employees' work is not under copyright in the United States. Not legal
  advice.
- [`2026-11-20-public-domain-scores.md`](2026-11-20-public-domain-scores.md),
  which editions and score files of Grieg's "In the Hall of the Mountain King" and Beethoven
  HumanityOS may encode from or import: the compositions (Grieg died 1907, Beethoven 1827), the US
  cutoff (published before 1931, Circular 15a; no restoration for an 1888 German edition), the EU's
  30-year and Germany's 25-year critical-edition rights and the US "musical editing" rule (so no
  modern Urtext), transcription as no authorship; Mutopia's public-domain piano Mountain King, Für
  Elise and Symphony No. 5, OpenScore (CC0), TROMPA (CC BY 4.0, five files from a 1976 Henle edition
  to avoid), IMSLP's 1888 Peters scans (its robots bar automated downloads); the orchestral Mountain
  King is ours to encode. Not legal advice.
- [`2026-11-20-openmoji.md`](2026-11-20-openmoji.md),
  hosting OpenMoji's emoji pictures ourselves (the operator's choice): CC BY-SA 4.0 for the
  graphics and LGPL-3.0 for its code (unused), the exact credit its README asks for and where,
  the release zip carrying no licence of its own, why showing unchanged pictures leaves our own
  licences alone (a collection, not an adaptation), and why volunteers' emoji must be drawn from
  scratch to be CC0. openmoji.org bars ClaudeBot and was not read. Not legal advice.
- [`2026-11-20-csam-reporting.md`](2026-11-20-csam-reporting.md),
  the US part of the 10 October report-duties finding re-checked against the official current US
  Code (through Pub. L. 119-142): 18 U.S.C. 2258A unchanged for a server operator since the 2024
  REPORT Act (its last amendment, Pub. L. 119-60 of December 2025, concerns NCMEC); the report to
  the CyberTipline, a year's preservation, no duty to monitor or scan (2258A(f)), the limited
  liability in 2258B; the STOP CSAM Act still not law; whether a volunteer's server is a
  "provider" still a lawyer's question. The ground for docs/legal/content-policy.md. Not legal advice.
- [`2026-11-20-svg-rasteriser.md`](2026-11-20-svg-rasteriser.md),
  which SVG renderer the desktop should draw the emoji pack with (emoji.md rung 2): resvg with usvg
  and tiny-skia (Apache-2.0 OR MIT, and BSD-3-Clause, quoted), what egui_extras uses, the 12 crates
  (about 909 KiB) resvg 0.50 would download against 0.45.1's 10, the alternatives declined (lyon,
  vello, NanoSVG, librsvg, zeno, a renderer of our own) and the recommended Cargo.toml line. Not
  legal advice.
- [`2026-11-20-dependency-licences-and-agpl.md`](2026-11-20-dependency-licences-and-agpl.md),
  whether the 746 packages linked into the six programs may be distributed in an AGPL-3.0 program:
  none GPL-family, unknown or proprietary; 712 notice-only permissive, and the 34 others quoted from
  their own texts (MPL-2.0 symphonia naming the AGPL 3.0 a Secondary License, Unicode-3.0 ICU4X,
  CDLA-Permissive-2.0 webpki-roots, the OFL and Ubuntu font licences of egui's fonts), the ASF on
  Apache-2.0 into GPLv3; the FSF licence list refused (HTTP 429). Not legal advice.
- [`2026-11-20-beethoven-5-metronome.md`](2026-11-20-beethoven-5-metronome.md),
  Beethoven's own metronome mark for the first movement of his Fifth Symphony: a half note = 108,
  read from the table he set by Maelzel's metronome in the Allgemeine musikalische Zeitung of
  17 December 1817 (columns 873 and 874, the Bavarian State Library's copy on the Internet Archive),
  which the score player already plays (216 quarter notes a minute in 2/4); the oboe's Adagio
  cadenza has no mark of his, so its 60 quarter notes a minute is our own choice.
- [`2026-11-20-orchestra-broadcast-rights.md`](2026-11-20-orchestra-broadcast-rights.md), orchestral
  music in the game: which recordings are free, and what streaming a live orchestra would need.
  (Listed 2026-12-17 from its own title.)
- [`2026-11-21-dxc-redistribution.md`](2026-11-21-dxc-redistribution.md),
  the Windows download's `dxcompiler.dll` and `dxil.dll`: a NEGATIVE finding for the copies shipped so
  far (the Windows SDK's tools-folder copies, not on the SDK's REDIST.TXT list; even listed copies
  carry an end-user-agreement and indemnity condition an open download cannot meet), DXC's own licence
  (University of Illinois/NCSA, not MIT), `dxil.dll`'s Microsoft licence dropped from DXC's packages
  since February 2025, current wgpu needing only `dxcompiler.dll`; the options (DXC's GitHub release
  with its LICENSE.TXT beside the DLLs, recommended; a wgpu upgrade; a source build; stop bundling)
  for the operator. Not legal advice.
- [`2026-11-21-cooking-safety-facts.md`](2026-11-21-cooking-safety-facts.md),
  what cooking rung 1 teaches (docs/design/cooking.md) and from where: CDC's safe internal temperatures
  and its seafood exception to "colour does not tell you", CDC's egg lines (firm; egg dishes 160 F),
  FDA's Bad Bug Book on kidney beans (boil 30 minutes; slow cookers at 75 C or less fail), CDC's raw
  dough and raw egg, USDA's retention factors (Release 6) and SR Legacy 16028; the refutation pass's
  eleven corrections, and which numbers are game choices.
- [`2026-11-21-preserving-safety-facts.md`](2026-11-21-preserving-safety-facts.md),
  what preserving rung 1 teaches (docs/design/preserving.md) and from where: the USDA guide's tested
  canning tables as NCHFP prints them (applesauce, carrots, potatoes, by jar size and altitude), the
  pH 4.6 line and CDC's pressure-canner-only rule, CDC's botulism pages and FDA's onset, NCHFP's and
  Colorado State's drying figures, USDA FoodData Central rows; the University of Kentucky country ham
  recorded for salting's rung 2, and what no source gives (a home dry-salt ratio for salt fish); the
  refutation pass's four corrections, and which numbers are game choices.
- [`2026-11-21-widevine-licensing.md`](2026-11-21-widevine-licensing.md),
  how a browser or app gets Widevine (a licence agreement with Google, no fee stated; castLabs' signing
  written for its Electron builds), what Netflix, Disney+ and Prime Video require, which browsers hold it,
  and the AGPL Installation Information question stated for a lawyer. Paid streaming: no route a
  project like ours can simply take.
- [`2026-11-22-paid-server-and-platform-rules.md`](2026-11-22-paid-server-and-platform-rules.md),
  the legal and platform side of a paid server beside the free one: AGPL-3.0 allows charging (and
  section 13's source offer), Google Play's billing rule for in-app subscriptions and selling on the
  website instead, payment processors and merchants of record (Lemon Squeezy closing), federal tax
  basics; the research scan is docs/reference/research/2026-11-22-project-funding. Not legal advice.
- [`2026-11-28-android-self-update.md`](2026-11-28-android-self-update.md),
  whether the phone app may install its own update without the person confirming: yes on Android 12
  and later for an update of itself, with `UPDATE_PACKAGES_WITHOUT_USER_ACTION`, a recent target and
  "Install unknown apps" allowed by the person; never the first install, never on Android 11 and
  older, and Android may still ask. Android does not reopen an app it replaced.
- [`2026-11-29-brand-logos-for-profile-links.md`](2026-11-29-brand-logos-for-profile-links.md),
  whether the Profile page may show each of the 24 recognised sites' real logo (from Simple Icons,
  unaltered, in its colour) on a person's link to their own page there. Simple Icons is CC0 1.0 but
  waives no trademark and asks users to follow each brand's rules; 23 of the 24 are in release
  16.39.0, LinkedIn removed after Microsoft's legal notice and now a "Forbidden Brand". Each brand's
  own words quoted: not allowed for TikTok (prior written permission) and GitLab (logo requests for
  app screens refused); LinkedIn only from its own files under its terms; Kick and Bandcamp unread
  (their robots.txt refuses our agents); the rest allowed, most with conditions (Facebook never with
  the word "Facebook" beside it, YouTube only on channel links and its approval form, Bluesky's
  #0560FF and Rumble's #84C742 over Simple Icons' values, Instagram at 29 px, Meta's request for its
  own files). An implementation spec (slug, colour on a white tile, on-screen words for a withheld
  logo) and the operator's four decisions. Not legal advice.

- [`2026-11-29-stream-live-status.md`](2026-11-29-stream-live-status.md),
  how an app or a server can know someone is streaming live on Twitch, YouTube or Rumble, and may it
  show and embed it: a person saying "I'm live" themselves needs no permission; Twitch can be checked
  with no secret only by a signed-in Twitch user (a Public client) or by a server holding its own
  secret; YouTube cannot be checked by the open-source app as its policies are written (no API
  credentials in open source); Rumble only by the creator's own Live Stream API address, which
  carries their stream key; no scraping on any of the three; embedding through each platform's own
  player, unobscured, adverts intact. The plan built on it: docs/design/stream-live-status.md.
- [`2026-11-29-twitch-developer-agreement.md`](2026-11-29-twitch-developer-agreement.md),
  what accepting Twitch's Developer Services Agreement (last modified 12/04/2024) commits the project
  to, read whole: with no legal entity the person who registers signs personally; it already binds once
  Twitch's player is embedded, app or not; Client IDs public, secrets never; 24-hour cache, no sharing
  or re-syndication of Twitch data; Twitch's own player only, adverts and marks untouched, not on sites
  that target children under 13, no fee for watching; revocable at will; an uncapped indemnity;
  California law. Red flags: the personal indemnity, rung 3's automatic "I'm live" as possible sharing
  of Twitch data, the recoloured Glitch icon.
- [`2026-11-29-youtube-rumble-contacts.md`](2026-11-29-youtube-rumble-contacts.md),
  where to ask YouTube and Rumble in writing: YouTube through its API Services audit form
  (support.google.com/youtube/contact/yt_api_form), which needs a Google Cloud project and accepting the
  API terms; Rumble publishes no permissions contact, so support@rumble.com, then Rumble Legal (the
  address at the foot of rumble.com/s/privacy, or by post). The letters: docs/outreach/drafts/.
- [`2026-11-30-philippines-data-privacy-act.md`](2026-11-30-philippines-data-privacy-act.md),
  a chat server for a Philippine village under the Data Privacy Act of 2012 (RA 10173, read on
  lawphil): whoever decides what the server collects is the "personal information controller", a
  rented machine's host a processor; the Act covers any server in the Philippines and any local
  volunteer, and Section 6 may reach a Singapore server run from abroad (open); the notice's eight
  items (Section 16(b), including the right to complain to the National Privacy Commission), a named
  accountable person, security, "prompt" breach notice, and the rights. The Implementing Rules and
  the registration circular could not be read (the Commission's site and the Official Gazette show
  robot checks), so the breach deadline and the registration thresholds are open. Not legal advice.
- [`2026-11-30-singapore-pdpa-hosting.md`](2026-11-30-singapore-pdpa-hosting.md),
  a server rented in Singapore under the Personal Data Protection Act 2012, from the PDPC's Key
  Concepts guidelines (revised 29 April 2026; Singapore Statutes Online refused): the Act reaches
  data collected abroad while it is in Singapore; the host is a data intermediary with three duties;
  the renter (any individual, anywhere; a volunteer counts as an employee, leaving the project
  responsible) carries all ten, including a data protection officer and a three-day breach clock;
  moving data out needs comparable protection or a listed route (consent, publicly available, data
  in transit), which touches federation and backups. Not legal advice.
- [`2026-11-30-philippines-cybercrime-act-preservation.md`](2026-11-30-philippines-cybercrime-act-preservation.md),
  what a "service provider" must keep under RA 10175: six months of traffic data and subscriber
  information from each transaction (a standing duty as the Supreme Court's body text reads it),
  content only on order; Disini (2014) struck down Sections 4(c)(3), 12 and 19 and kept 13, 14, 15,
  17 and 20; RA 11930 (2022) adds duties for "internet intermediaries" (terms, six months'
  preservation, 24-hour removal, a three-day report, detection measures "compatible with" the
  service). Whether either reaches a free volunteer server, and the conflict with 3-day logs, is the
  key lawyer's question. Not legal advice.
- [`2026-11-30-philippines-registration-and-encryption.md`](2026-11-30-philippines-registration-and-encryption.md),
  whether users or apps must register in the Philippines and whether encryption is restricted: the
  SIM Registration Act (RA 11934) covers SIM cards only, and no Act of 2022 to 2026 on lawphil's
  lists registers app or social media accounts (an earlier 2022 bill could not be read); the
  Konektadong Pinoy Act (RA 12234) registers network operators and counts VoIP, very probably not an
  app (open); no law found restricts encryption, while courts can order interception and production
  (Anti-Terrorism Act Section 16, upheld in 2021) and assistance (RA 10175 Section 15). Not legal
  advice.
- [`2026-12-01-us-privacy-regulators.md`](2026-12-01-us-privacy-regulators.md),
  where a person in the United States may complain about a small, free, volunteer-run server, and
  which US privacy laws reach one. The FTC (Section 5 names "persons, partnerships, or
  corporations"; its "corporation" needs a profit purpose; whether a free server is "in or
  affecting commerce" is open; USA.gov sends complaints to reportfraud.ftc.gov) and each state's
  attorney general (USA.gov's list) are listed in `data/server/regulators.json`; California's CPPA
  is not, because the CCPA reaches only for-profit businesses over a threshold. COPPA needs
  "commercial purposes" and leaves out non-profits; the privacy page's under-13 line already fits.
  Breach laws are per state (New York 899-aa and Florida 501.171 quoted: listed unencrypted items,
  thirty days, the attorney general told); a server holds none of the listed items in plain form
  today, uploaded files aside. Consumer health data laws (Nevada quoted) count receiving vital
  signs as collecting; no health detail reaches a server today. The FTC's own sites refused
  automated reading. Not legal advice.
- [`2026-12-05-emoji-fallback-font.md`](2026-12-05-emoji-fallback-font.md), which one-colour emoji
  font should fill the gaps the emoji pack's pictures leave. (Listed 2026-12-17 from its own title.)
- [`2026-12-07-noto-fonts-every-script.md`](2026-12-07-noto-fonts-every-script.md),
  whether the desktop app may ship one Regular file of each of the 206 non-CJK Noto families: yes.
  The repository's licence file and every font's own licence field are the SIL Open Font License
  1.1, which lets fonts "be bundled, embedded, redistributed and/or sold with any software" when
  each copy carries the copyright notice and the licence and no font is "sold by itself"; no
  Reserved Font Name is declared anywhere. 203 files ship (27.7 MB) in `data/fonts/noto/` with
  `OFL.txt`; the duplicate Noto Sans and the two test fonts were left out. Each file's git object
  id, size and TrueType signature were checked before it was copied. Not legal advice.
- [`2026-12-07-word-ends-thai-lao-khmer-burmese.md`](2026-12-07-word-ends-thai-lao-khmer-burmese.md),
  where the desktop app may get the word ends that wrap Thai, Lao, Khmer and Burmese lines: ICU4X's
  `icu_segmenter` 2.4 with its word lists (Unicode-3.0, use "without restriction" with the notice
  carried). ICU built its Lao and Burmese lists from lists under BSD-style terms asking a binary
  distribution to reproduce their notices "in the documentation", so `LICENSES.md` does. Not the
  LSTM model (ICU4X calls it "a machine learning model"; no AI model ships in the app), and not egui
  PR #8836's copy of the same lists (4.36 MB of text, longest match, unmerged). Not legal advice.
- [`2026-12-08-sky-survey-teams.md`](2026-12-08-sky-survey-teams.md), what the sky maps published by
  survey teams allow (HI4PI, H-alpha, CO, radio, X-ray, gamma). (Listed 2026-12-17 from its own
  title.)
- [`2026-12-08-sky-star-parameters.md`](2026-12-08-sky-star-parameters.md), what data draws a star
  as it really looks, under what licence, and which stars have been seen as discs. (Listed
  2026-12-17 from its own title.)
- [`2026-12-08-sky-nasa-archives.md`](2026-12-08-sky-nasa-archives.md), whether the project may ship
  whole-sky maps from NASA's archives (LAMBDA, HEASARC, IRSA, MAST, Fermi), and on what terms.
  (Listed 2026-12-17 from its own title.)
- [`2026-12-08-sky-jaxa-akari.md`](2026-12-08-sky-jaxa-akari.md), whether the project may ship
  AKARI's far-infrared all-sky maps, and on what terms. (Listed 2026-12-17 from its own title.)
- [`2026-12-08-sky-image-publishers.md`](2026-12-08-sky-image-publishers.md), whether HumanityOS may
  use the space agencies' element-filter pictures of famous objects, and their raw data. (Listed
  2026-12-17 from its own title.)
- [`2026-12-08-sky-esa-archives.md`](2026-12-08-sky-esa-archives.md), whether the project may ship
  Planck, INTEGRAL and other ESA whole-sky maps, and on what terms. (Listed 2026-12-17 from its own
  title.)
- [`2026-12-08-sky-deep-sky-catalogues.md`](2026-12-08-sky-deep-sky-catalogues.md), which openly
  licensed catalogue of famous sky objects HumanityOS can ship. (Listed 2026-12-17 from its own
  title.)
- [`2026-12-08-sky-cultures.md`](2026-12-08-sky-cultures.md), which cultures' constellations
  HumanityOS may show, under what terms, and with what care. (Listed 2026-12-17 from its own title.)
- [`2026-12-08-sky-constellation-data-provenance.md`](2026-12-08-sky-constellation-data-
  provenance.md), where the project's two constellation files came from, and under what licence.
  (Listed 2026-12-17 from its own title.)
- [`2026-12-11-contributions-outside-pull-requests.md`](2026-12-11-contributions-outside-pull-
  requests.md), what records a contributor's agreement when work arrives outside a pull request,
  such as through the app. (Listed 2026-12-17 from its own title.)
- [`2026-12-13-device-settings-formats.md`](2026-12-13-device-settings-formats.md),
  whether HumanityOS may learn a mouse or keyboard maker's private settings format (from its public
  WebHID page's JavaScript, from USB traffic of its Windows app, or from other open projects), write
  its own code to change those settings, and publish the formats as CC0 data. Probably yes, taking
  the format and never the code: methods of operation and device command codes are unprotected (17
  U.S.C. 102(b), Lotus, Mitel; EU Article 1(2) and SAS Institute's "format of data files"; China
  Article 6), and Google v. Oracle left copyrightability undecided. The SOLAKAKA E9 Pro's settings
  page (published by Shenzhen Yuandaxin), its script, Solakaka's site terms (which govern only
  solakaka.com), its driver centre and the installed Windows app state no licence or ban on reverse
  engineering. Observing a running program cannot be forbidden by contract in the EU and UK (Articles
  5(3) and 8; sections 50BA and 296A), but US courts enforced clicked bans (Bowers, Davidson), so read
  the app's licence before recording it. GPL-2.0-only code cannot enter an AGPL program (FSF matrix);
  no open licence lets files be relabelled CC0, so device files are written from facts. Encryption is
  a hard stop (1201, Chamberlain against MDY). The EU product liability directive leaves out
  non-commercial free software (open whether that covers HumanityOS). Not legal advice.
- [`2026-12-13-noto-sans-cjk.md`](2026-12-13-noto-sans-cjk.md), whether the desktop app may ship
  Noto Sans CJK, so it draws Chinese, Japanese and Korean itself. (Listed 2026-12-17 from its own
  title.)
- [`2026-12-14-project-universe-game-title.md`](2026-12-14-project-universe-game-title.md),
  whether the game inside HumanityOS may be titled "Project Universe" without colliding with
  someone else's rights. Probably yes: no live registration or application for PROJECT UNIVERSE in
  the USPTO's register or in TMview's 81 offices (a Norwegian "Project Universe" for project
  management expired in 2022; a US PROJECTUNIVERSE for business software was abandoned in 2001), and
  no such title on Steam or GOG. Limits: "universe" is crowded in US game marks (172 live) and the
  USPTO twice required "PROJECT" disclaimed; four free fan-made VR downloads on itch.io use the exact
  title; the project's own use from 2019 (free builds in 2023) may count as use in commerce
  (Planetary Motion, free GPL software) but may be abandoned after the rename. Abroad, registration
  decides (EU Article 6). Being free does not exempt the game. Apple, Google, Epic and Meta stores
  were not searched directly. Not legal advice.
- [`2026-12-16-consoles-handhelds-and-chromebooks.md`](2026-12-16-consoles-handhelds-and-chromebooks.md),
  what HumanityOS can run on beyond PCs and phones, and why not. The Steam Deck and other AMD
  SteamOS devices should run the Linux download from Desktop Mode (a read-only system image, a
  writable home), and Valve documents adding any program to Game Mode; SteamOS's C library against
  the 2.35 floor is unchecked, and the ARM64 Steam Frame translates x86-64 through FEX. A Steam
  listing costs 100 USD per product with identity, tax and bank checks; Valve calls copyleft
  licences "problematic" beside its SDK and bars crypto-exchange apps. Xbox: no route for our
  download (Developer Mode runs your own UWP builds on up to three consoles, for testing). PS5: no
  route found. Switch: Nintendo's NDA programme only, and Switch 2 access is closed. Chromebooks:
  the Linux download runs on Intel and AMD models without graphics acceleration (Google supports
  none for Linux apps), not on ARM models; the APK installs over ADB. Every limit found is a
  platform holder's rule or design; no source names a law or a patent. Not legal advice.
- [`2026-12-17-hos-coin-notice.md`](2026-12-17-hos-coin-notice.md),
  whether HumanityOS may name the HOS meme coin on Pump.fun as its own, and what the notice must
  say. The FTC Endorsement Guides want the maintainer's creator fees and holding disclosed beside
  the address, unavoidably; the SEC and CFTC's March 2026 interpretation treats such a meme coin as
  not a security unless the project's own channels promise work toward profits; creator fees are
  income when received. Not legal or tax advice.
- [`2026-12-19-hos-price-card.md`](2026-12-19-hos-price-card.md),
  whether HumanityOS may show a live price card for the HOS coin in its #crypto channel, what the
  card would have to say and where the price would come from. No source forbids or requires it.
  The FTC's words put the notice on the card itself (same screen, unavoidable); the SEC and CFTC's
  March 2026 interpretation says nothing about showing a price and still draws the line at promises
  of work. Price sources compared for server-side fetching (so no outside company learns who reads
  the channel): Pump.fun's website bars programs; GeckoTerminal (CoinGecko's terms) and Jupiter
  require a "Powered by" line and more; DexScreener allows commercial use with no credit line but
  can withdraw access; the coin's own pool read on the Solana blockchain carries no company's API
  terms. Options A (no card) and B (a card with the notice on it) set out for a community vote. In
  the Library. Not legal advice.
- [`2026-12-20-hos-holders-group.md`](2026-12-20-hos-holders-group.md),
  whether a private "Comma Club" chat group open only to holders of more than $1,000 of HOS, run by
  the maintainer who receives its creator fee, changes the 17 December finding, and what its invite
  and the group must avoid. No source forbids it; the SEC and CFTC's March 2026 interpretation names
  holders-only chatrooms as a holders' use of a meme coin, but counts direct private messages as a
  channel where promises of work toward profits create an investment contract. The CFTC's
  anti-fraud (recklessness enough) and anti-manipulation rules reach spot crypto, its advisory
  describes pump-and-dump chat rooms, and Pump.fun section 3.3 forbids manipulating messages on any
  platform: no coordinated trading talk, no promises, no benefits. The invite carries the creator
  fee disclosure itself (FTC staff: a home-page notice does not carry over). A wallet address tied
  to a person is personal data under the GDPR (EDPB, July 2026). No newer rule found. In the
  Library. Not legal advice.
- [`2026-12-21-darkproof-spec-cc-by.md`](2026-12-21-darkproof-spec-cc-by.md),
  whether HumanityOS may implement DarkProof's radio wire format and copy its test vectors now that
  DarkProof put its `spec/` folder under CC BY 4.0 (commit `74fd1ff7`, 2026-12-21). Yes: the README
  licenses "Everything in this folder", the two vector programs included, and allows implementing
  "also in software under another licence"; the `LICENSE` is the unaltered legal code. Implementing
  the format needs no licence anyway (17 U.S.C. 102(b), Circular 33); copying the vectors needs CC BY
  section 3(a)'s credit (DarkProof, https://darkproof.app, the copyright notice, the licence, the
  warranty disclaimer, changes stated). Limits: the Swift program builds only with an unlicensed file
  outside the folder, the emoji list is Matrix's (Apache-2.0), and no patent or name rights come with
  it. The FSF calls CC BY 4.0 compatible with every GPL version; Creative Commons' FAQ says its
  licences are not compatible with the major software licences (both quoted). Recommends the vectors
  in a test fixture folder with the licence and a source note beside them, never in CC0 `data/`, a
  line in `LICENSING.md` when they arrive, and no REUSE headers. Not legal advice.
- [`2026-12-21-real-market-data.md`](2026-12-21-real-market-data.md),
  whether the numbers of Earth's real market (prices and a year's production of 38 goods, in
  `data/market/earth.json`) may ship in CC0 `data/`. Yes: each is one figure a year, a fact copyright
  does not cover (*Feist*), and 99 of the 101 were read in US federal publications (17 U.S.C. 105; the
  EIA's and USGS's own statements quoted). The two new-vehicle prices come from a book with no stated
  licence, so they are cited as facts only. Prices companies gather and the USGS prints: one yearly
  average per metal and no more, a judgement. Not used: the World Bank's and FAO's CC BY 4.0 data,
  FRED, OICA, and every source that refuses automated reading. A new source needs its own finding.
- [`2026-12-22-chemistry-and-medical-wording.md`](2026-12-22-chemistry-and-medical-wording.md),
  whether the app's short lines about chemicals, metals, gases, poisons and wound care are true and warn
  a person who might act on them: the second half of the Chinese translators' list. Thirty-seven lines
  changed. Slaked lime is a strong base and burns; TNT is not safe to handle; trichloroethylene is a known
  cause of cancer; radiation kills about half of people at 2.5 to 5 gray; beryllium copper dust causes
  lung disease; antiseptic stays out of the wound itself. A second pass took the poisons table: only the
  CALCIUM salt of EDTA treats lead (the plain disodium salt has killed), cadmium and chromium have no
  antidote, phosgene's lungs can fill from 30 minutes, and the first aid for a snake bite, a jellyfish
  sting and a swallowed poison is now in the cells; the table's cut-off last row (staph enterotoxin B) is
  complete. Also wrong facts (nylon, octane, silver, curium, tungsten hexafluoride, steels and bronzes),
  FSANZ's day counts for bitter cassava, and metric beside US garden measures. Sources: NIOSH, OSHA, CDC,
  NCI, EPA, FDA, NIST, USGS, NOAA, ATSDR, NHS, MedlinePlus, healthdirect, FSANZ, NCCIH and Los Alamos.
  Still open: the densest gas, quartz against feldspar, whether the CDC's radiation figures assume hospital
  care, and pralidoxime for a carbamate alone. Not medical advice.
- [`2026-12-22-food-and-first-aid-wording.md`](2026-12-22-food-and-first-aid-wording.md),
  whether the app's short lines about food, garden plants, medicine plants, first aid and chemicals are
  safe to follow in life. All 25 doubts the Chinese translators wrote down led to a change, two of them
  only half right; the danger was mostly in missing steps (peel potatoes and use more pressure higher up
  when canning, no slow cooker for beans, no fava beans with G6PD deficiency, St John's wort and other
  medicines, comfrey never on broken skin). Cooking does not break down taro's calcium oxalate, and
  boric acid is no antiseptic for a wound. Nine more findings cover the other lines of the same kind.
  Sources: NCHFP, FDA, CDC, WHO, EFSA, BfR, FSANZ, NHS, MedlinePlus, NCCIH, EMA, OSHA, Poison Control and
  university extensions. Still open: boiling times for green bean pods and lima beans, and 500 mL jars.
  Not medical advice.
- [`2026-12-22-recycling-losses.md`](2026-12-22-recycling-losses.md),
  how much of a thing is lost when it is melted and used again, for the home's recycler. Not a legal
  question: the game's numbers rest on it. Clean thick scrap comes back almost whole (steel 98%, aluminium
  and copper 99%, glass 98%); foil, paint and dirt cost metal; plastic loses 7 to 16%; gold a hundredth of
  a percent. An arc furnace took 0.7 kWh a kilogram. Sources: EPA, DOE, the Bureau of Mines, USGS, JOM 2005,
  LLNL, LBMA. No source read for nickel, stainless steel, bronze, platinum or rubber.
- [`2026-12-22-real-ore-and-printing.md`](2026-12-22-real-ore-and-printing.md),
  how much metal real ore and real asteroid rock hold, and how fast real printers lay metal and plastic.
  Not a legal question: it is here because the game's numbers rest on it. Gold mines dig 1.29 g a tonne
  from open pits and 4.15 underground (2021); a tonne of common stony asteroid holds 272 kg of iron but
  90 g of copper, 0.22 g of gold and 0.06 g of silver (Lodders 2021); fine metal printing is 0.1 to 0.5
  kg an hour, wire 2 to 18, coarse steel grain 5.2 in a real three-day run. Names the sources that
  refused this reader.
- [`2026-12-22-unicode-security-licence.md`](2026-12-22-unicode-security-licence.md),
  the crate that knows which letters look alike, for names in any alphabet. Its code is MIT or Apache-2.0
  and the Unicode table inside it is under the Unicode License v3; both ask only for their notice, and the
  website's generated list must carry it at its top.
- [`2026-12-22-wallet-laws-and-sky-wording.md`](2026-12-22-wallet-laws-and-sky-wording.md),
  whether the app's lines about crypto wallets, some laws, the night sky, eight garden plants and its
  own licences are true. The wallet guide had the most to fix: Circle and Tether can freeze USDC and
  USDT, USDC fell below 90 cents in March 2023, the 24 words typed into another wallet app show an empty
  wallet and give away the identity, and crypto trading is illegal in mainland China (notice 42 of 2026),
  so the guide now says to check the law. Eleven southern constellations carried the northern season. Two
  official sources disagree on the comet with the shortest orbit. Kitsap County's buffer for streams with
  fish habitat has been 200 feet, not 150, since April 1, 2025. Still open: bank withdrawal costs, and
  what the Chinese page should say. Not legal or investment advice.
- [`2026-12-22-passing-on-payments.md`](2026-12-22-passing-on-payments.md),
  whether whoever runs a server becomes a "money transmitter" by passing on a crypto payment a person made
  and signed themselves. Most likely not under the United States' federal guidance, which asks who controls
  the money, but it is not settled (18 U.S.C. 1960 is written more broadly; a bill has not passed), and state
  law and other countries were not read. So passing payments on is off until a server's owner turns it on.
- [`2026-12-22-jupiter-trades.md`](2026-12-22-jupiter-trades.md),
  whether the Wallet page may trade coins through Jupiter. No: a platform holder's rule. Its terms leave out
  the United States and other countries, and ask whoever builds on it to monitor every wallet.
- [`2026-12-22-publishing-coin-income-and-a-coin-checker.md`](2026-12-22-publishing-coin-income-and-a-coin-checker.md),
  whether the Money page may show what the maintainer earns from HOS, holds, trades and pays to promote
  beside the project's costs, and whether the Wallet may check any coin's on-chain facts. Yes to both: no
  source forbids either. The March 2026 interpretation turns on promises of work, and names "sources of
  funding" among the parts of one, so coin money is never shown as paying for work to come. Published
  figures must be true and not half the story (17 CFR 180.1); a paid post says so itself (16 CFR Part 255);
  a promise to post before a sale is optional and becomes false when broken. A checker with the same facts
  for everybody is not an adviser, broker or exchange as defined, but must say its maker earns from one coin.
  Solana's public endpoint refuses the largest-accounts question, and Pump.fun's developer files have no
  licence. Ends with 27 lines for the page. Nothing newer than 20 December found; sec.gov could not be
  read. Not legal, tax or investment advice.
- [`2026-12-23-a-price-chart-for-any-coin.md`](2026-12-23-a-price-chart-for-any-coin.md),
  where past prices for a chart in the coin checker could come from. No source is free, open and complete.
  Recommended, not adopted: our server's own hourly readings, which start empty. Solana's own record must be walked
  back trade by trade. CoinGecko's terms (which cover GeckoTerminal) ask for a linked credit, a user agreement
  naming it and no public statement about it. DexPaprika's free plan is short and not commercial. DefiLlama did not
  know HOS. Not legal or investment advice.
- [`2026-12-23-emergency-and-crisis-lines.md`](2026-12-23-emergency-and-crisis-lines.md),
  the numbers for an ambulance, the fire brigade, the police, a poisoning and a crisis of the mind in
  mainland China, Hong Kong, Macao, Singapore and Taiwan, each from an official page. Mainland China's
  12356 need only run 18 hours a day; no poison line for the public was found in Hong Kong, Macao or
  Singapore. Also Article 184 of mainland China's Civil Code, on helping in an emergency. The source for
  the numbers in *First Aid Until Help Arrives* and *Mental Health Under Strain*. Not legal or medical advice.
- [`2026-12-23-flash-and-pattern-limits.md`](2026-12-23-flash-and-pattern-limits.md),
  what counts as a harmful flash or pattern on a screen, from WCAG 2.2 and ITU-R BT.1702-3: a tenth of white and back,
  three a second at most, a film by a quarter of its picture. Film grain of one dot does not count. Still stripes over
  40% of the screen can be harmful too, and three of our looks drew them. Not medical or legal advice.
- [`2026-12-23-cloud-rendering-patents.md`](2026-12-23-cloud-rendering-patents.md),
  whether anybody holds a patent on the way we plan to draw clouds (blocks of density with distances, from our own simulation, finer
  noise near the eye). Nothing found in the way; a pending Chinese application and three live patents each need a step we leave out,
  and the four steps are listed. A search by hand on the web, not a professional one. Not legal advice.
- [`2026-12-25-emergency-numbers-spanish-speaking-countries.md`](2026-12-25-emergency-numbers-spanish-speaking-countries.md),
  the ambulance, the fire brigade and the police in Spain and 15 Spanish-speaking countries of the Americas, each on two
  governments' travel pages or on the country's own. The pages disagree about the ambulance in Bolivia, Nicaragua and
  Paraguay, so the guide says so and leaves them out. The source for the numbers in *First Aid Until Help Arrives* and
  in `data/safety/outside_help.json`. Not legal or medical advice.
- [`2026-12-28-emergency-numbers-22-countries-and-a-second-look.md`](2026-12-28-emergency-numbers-22-countries-and-a-second-look.md),
  the ambulance, the fire brigade and the police in 22 countries where Filipino, Hindi, Bengali, Portuguese, Indonesian,
  French, German, Russian and Japanese are spoken, each on a page of the country's own, and the guide's earlier rows read a
  second time, which changed El Salvador, Honduras and Argentina. Algeria, Angola, the Democratic Republic of the Congo,
  Haiti, Morocco and Mozambique could not be confirmed and are left out. A source of *First Aid Until Help Arrives* and
  of `data/safety/outside_help.json`. Not legal or medical advice.

- [`2026-12-25-measured-skin-tones.md`](2026-12-25-measured-skin-tones.md),
  whether the game may set its African skin tones by the International Skin Spectra Archive (147
  African people, 2025). Yes, from the article and its figures (CC BY 4.0, with credit); the
  archive's own table states no licence and is not used.
- [`2026-12-25-what-earth-law-is.md`](2026-12-25-what-earth-law-is.md),
  what the Laws page can say for the whole Earth, which no parliament makes laws for: eight things no country may do (the UN
  International Law Commission's list), three treaties nearly every country has joined, with counts and dates, and the Universal
  Declaration of Human Rights, which is no treaty. Names the treaties not read yet, which stay off the page. Not legal advice.
- [`2026-12-26-real-landmarks-as-3d-models.md`](2026-12-26-real-landmarks-as-3d-models.md),
  whether the game may contain our own 3D models of the Space Needle, the two Tacoma Narrows bridges and the floating bridges.
  The bridges: yes, a bridge has no copyright. The Needle: yes with five conditions, in the scene and by name on the map, never
  in a logo, on goods or as a file to print. Lists the published dimensions with their sources. Not legal advice.
- [`2026-12-24-stored-cloud-light-patents.md`](2026-12-24-stored-cloud-light-patents.md),
  the same question for light worked out ahead and kept in the cloud. The Microsoft patent that describes it lapsed in 2019; six
  neighbours are over too. Two live Chinese patents and an application each need a step we leave out: no sky light kept by the hour
  and blended by the clock. A search by hand on the web, not a professional one. Not legal advice.
- [`2026-12-24-water-methods.md`](2026-12-24-water-methods.md),
  which published ways of simulating and drawing water are free to use. The older ones are (PIC/FLIP, shallow water by
  Kurganov and Petrova, Zhu and Bridson's surface, marching cubes). Four famous newer ones are patented in the United
  States: position based fluids (NVIDIA, 2033), the affine step in MLS-MPM (Disney, 2037), narrow band FLIP (2034) and a
  splash played back as changing meshes (Warner Bros., 2041). Says what we use instead. Not legal advice.
- [`2026-12-28-navigation-lights.md`](2026-12-28-navigation-lights.md),
  which side of a ship is red and which is green, how wide each light shines and how bright it must be. Red left, green
  right, white behind, at sea (33 CFR 83.21, 83.22, 84.14) and on airplanes (14 CFR 25.1385, 25.1401) alike. Not found:
  a maker's page saying what cargo spacecraft show. Not legal advice.
- [`2027-01-01-mhr-body-licence.md`](2027-01-01-mhr-body-licence.md),
  may the game's people have a body whose shape was made from MHR, Meta's body model? Yes, with conditions: the shapes
  themselves are under Apache 2.0 (the licence lies in the archive), so the licence text, a word on what we changed and
  Meta's copyright line travel with the body, and nothing says that Meta takes part. Made from scans of real people;
  what Meta says about consent for the bodies was not found. Blender's human base meshes are CC0, its rig is not. Has
  the exact words for the credits. Not legal advice.
- [`2027-01-01-mit-living-wage-figures.md`](2027-01-01-mit-living-wage-figures.md),
  may the Donate page quote what MIT's Living Wage Calculator says one adult needs in Washington State? Yes: ten places or
  fewer may be used from the website when its own citation line stands beside them; more needs a licence. We use one, the
  whole state. Not legal advice.
- [`2027-01-01-thank-yous-for-tips.md`](2027-01-01-thank-yous-for-tips.md),
  may people who tip be thanked with a name, a title or a cosmetic? A name on a list, with the person's yes, stays a tip
  (Washington's tax office and the UK's say so). A cosmetic handed over for money is a sale: sales tax, registration,
  buyers' rights. Giving the same for any amount and for work helps but does not settle it. What Patreon, GitHub
  Sponsors, PayPal and Cash App say. A tip that arrives in HOS may count like any other, unnamed and with nothing extra;
  what the IRS wants written down for a tip in a coin. Not legal advice.
- [`2027-01-01-shop-commissions-in-the-app.md`](2027-01-01-shop-commissions-in-the-app.md),
  may the app or the game link to real shops for a commission? Not Amazon: its terms bar installed programs and showing
  its pages in our reader. eBay allows programs it approved in writing; other shops
  looked at. The FTC's words for the label and where it stands. Why we should never take the payment ourselves, and why
  the HOS coin must not be named as a way to pay. In what form a kiosk aboard the ship may stay: a marked door to the
  Shops page, no goods, hidden until turned on; US, EU, UK, Apple, Google and Steam. One shopping place instead, later with a headset:
  the door, asking for an age, what eBay and Awin let us show, 3D models of real goods, and names. Not legal advice.
- [2027-01-01: which real shops could we link to for a commission?](2027-01-01-shops-we-could-link-to.md): 71 shops by what
  people need (seeds, water, power, repair, tools, clothes, books, health, used goods, electronics), each with what its own
  page says about links in a program, and 15 networks. No plain yes: every yes needs the shop's approval first. eBay and the
  network Awin open the most; Amazon is the no. What a purchase of 50 dollars would bring at ten of
  them. The list itself is a data file beside it that can grow. Not legal advice.
- [`2027-01-01-install-button-and-california-app-stores.md`](2027-01-01-install-button-and-california-app-stores.md),
  does the Install button make HumanityOS an application store under California's age-signal law, in force since that day?
  Not settled, more likely outside. A button that opens the maker's own page is the safest form; "off by default" changes
  nothing; physical goods are excluded by name. An addition to the finding of 10 October 2026. Not legal advice.
- [`2027-01-01-us-tax-records-for-a-free-software-maker.md`](2027-01-01-us-tax-records-for-a-free-software-maker.md),
  what does somebody in the US who makes free software have to write down about money and coins they receive? Coins are income
  at their dollar value when received; whether a creator fee is received when it can be claimed or when it is claimed is open.
  Memberships, ad shares, tips and commissions; business or hobby; the payment days in January and April 2027; the fields of a
  record and how long to keep it; Washington's B&O tax, its eight reasons to register, and trade names; where to read an hour's price; questions for a tax adviser. General
  information, not advice to one person.
- [`2027-01-01-craft-patterns-with-respect.md`](2027-01-01-craft-patterns-with-respect.md),
  which craft patterns from around the world may we draw on the ship, with respect? Plain techniques (basket weave, checks,
  diamonds, log cabin, running stitch, stripes, twill, zigzag) are free; Aboriginal, adinkra, Guna, kente, Maasai, Māori and
  Navajo designs wait until somebody from there makes the patch, two of them by law; batik and kintsugi as techniques only; what a
  credit line says. Not legal advice.
- [`2027-01-01-real-makers-products-in-the-app.md`](2027-01-01-real-makers-products-in-the-app.md),
  may we show real makers and their products, and how? Free: the name in plain letters, facts we write down ourselves, a simple
  shape of our own, a link to the maker's shop, US recall notices. Logos, photos, faithful 3D models and live prices only with the
  maker's yes; no reading of shop pages by program. Who gives models and data away, what Apple asks of a web app, and a letter the
  operator can send. Not legal advice.
- [`2027-01-01-unclothed-figure-and-anatomy-lesson.md`](2027-01-01-unclothed-figure-and-anatomy-lesson.md),
  may the app hold an unclothed, non-sexual figure of an adult, and does it need an age check? By the US laws read, a schoolbook
  figure needs no check, and an "over 18" click adds nothing: a plain notice, off by default, is better. Locked content counts for
  a game's rating, and Apple may refuse a full figure, so a lesson would be a download of its own. Never a figure under 18.
  Nothing in the app changed. Not legal advice.
- [`2027-01-01-selling-3d-print-files.md`](2027-01-01-selling-3d-print-files.md),
  selling 3D models as files for printing, from Washington State: very likely a taxed "digital good"; a marketplace that collects the
  sales tax does not replace registering; what CGTrader, Gumroad and Patreon say about tax, share and rights, and which shops
  refused our reading; naming the phone a case fits, and whether its shape is free. General information, not advice to one person.
- [`2027-01-01-past-prices-of-a-coin.md`](2027-01-01-past-prices-of-a-coin.md),
  where the past prices for a candle chart of any coin can come from: from Solana itself, every trade from the day a coin is first
  looked at, and one price for each hour or day before that, about five questions each (measured). It needs a Solana server of the
  owner's own, for which a free plan is enough; CoinGecko's terms, read anew, still do not fit. Nothing is adopted yet.
- [`2027-01-01-app-and-game-stores.md`](2027-01-01-app-and-game-stores.md),
  what does each app and game store ask before HumanityOS can be in it? Steam, Microsoft, Google Play, Apple, itch.io, Flathub,
  Meta Quest, winget and more: cost, time, the name shown, coins, tips, AI, reporting and blocking, updates, pictures. One store
  edition without wallet, coin, tips and updater fits every store read; itch.io is the easiest. Epic's and GOG's own pages could
  not be read. An addition to the finding of 14 November 2026. Not legal advice.
