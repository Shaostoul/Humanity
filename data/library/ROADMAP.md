# HumanityOS Roadmap

> **STRATEGIC roadmap. For what is being worked on RIGHT NOW, read
> `docs/PRIORITIES.md`,** which is the tactical list and moves far faster than
> this file. This document is the themed, public view; when the two disagree,
> PRIORITIES is newer.
>
> **This is the source of truth for where HumanityOS is going.** It is both
> the public roadmap (so anyone can see what we are building and why) and the build
> to-do list (the maintainers work the items here in order). When the to-do list
> changes, this file changes, and the public roadmap at
> [united-humanity.us/roadmap](https://united-humanity.us/roadmap)
> updates with it. One list. Everyone sees the same thing.

**Mission:** end poverty and unite humanity, by giving every person (and every AI)
free tools to meet their own needs: water, energy, food, shelter, knowledge, and a
voice. Not a startup. Infrastructure for civilization. Everything here serves that.

## How to read this

Every item carries a status tag:

| Tag | Meaning |
|-----|---------|
| `[done]` | Shipped and live. You can use it today. |
| `[building]` | Actively being worked on right now. |
| `[next]` | Immediately queued, starts as soon as the active work lands. |
| `[planned]` | Designed and committed, not started yet. |
| `[future]` | On the long horizon. Real, but not scheduled. |

On the Roadmap page, in the app and on the website, each item is a world on a path through space: press one
to read it, or press **As a list** for the same as plain text.

**The text of a themed item is what "Read more" shows a person** on the Roadmap page: in plain words, what
they can do today, checked in the app and on the website, then "Still to do". No version numbers, no names
of parts of the code. The technical notes that stood here until 2026-12-25:
[history/2026-12-25-roadmap-technical-notes.md](https://github.com/Shaostoul/Humanity/blob/main/docs/history/2026-12-25-roadmap-technical-notes.md).

**Editing this file:** every item has an id and an icon after its status, and a short name and one plain line
in `data/i18n/en.json`. How to add one: [roadmap-flight.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/roadmap-flight.md), section 6.

A version in brackets at the very end of an item, like `(v0.342)`, marks when it shipped. It is not part of the text:
the page shows it beside the item's theme, and puts what is done in that order, the oldest first. The full
release history lives in `git log` and `docs/history/`.

This roadmap is **strategic** (the themes below). The day-to-day "what gets touched
this hour" detail lives in the maintainers' journal
(`data/coordination/orchestrator_state.json`).

---

## Right now

The active queue, strict-ranked. The top item is what is being worked on next.
Tactical, per-iteration detail lives in `docs/PRIORITIES.md` and
`data/coordination/orchestrator_state.json`; this is the strategic summary.

**Since 2026-12-04 the communication app comes first** (operator: "Let's focus on the communication
app side of things for now. Since this will be the most appealing to most people."). Item 1 below
outranks the game items under it, which are paused where they stand until the operator changes
the order (PRIORITIES TIER 0, "NOW"). Synced from PRIORITIES on 2026-12-18.

1. `[building]` <!-- now_talk chat --> **The communication app first: calls, phones, then organizing.** Calls that
   stopped after one or two, the website's mute, lost-audio repair and Send my log, and the fixes
   that would stop real people on phones (whole-app updates, the hang on reopening, swipe typing and
   emoji, notifications after a restart) all shipped in v0.1588.0; calls over TCP and TLS on port 443
   are live on united-humanity.us since 2026-12-09. What remains of the first two steps is one
   test session on a phone. NOW: organize and vote. Organisations rung 3 (events in the one
   Calendar, the organisation's chat and announcements in the one Chat) was built in both apps on
   2026-12-14; votes with the minute book (rung 6a) are being built. NEXT, in the operator's order:
   the village server (federation between servers run by different people, private messages across
   servers), marketplace polish, money. Detail: `docs/PRIORITIES.md` TIER 0,
   `docs/design/organisations.md` and `docs/design/mobile-pilot.md`.
2. `[building]` <!-- now_worlds globe --> **Planet-scale rendering realism**, the arc the project has been built
   around since v0.85x. SHIPPED: chunked-LOD Earth at true 1 m scale, live NASA weather
   and seven cloud families, Gerstner oceans, a real sun shadow map, SSAO, god rays and
   triplanar ground; then the realism pass (physical atmosphere, the ocean rework with
   depth-baked shorelines, synthesized Moon/Mars/Pluto terrain, geomorph LOD crossfades,
   a sky-view LUT); then the cloud arc, where the rosette and then the orbital "TV
   static" were each root-caused and fixed (v0.1326.0): cloud edges now widen with the
   sample footprint, so an edge seen from orbit stops being a per-pixel coin flip. Since
   then: weather is a place with a position and a radius rather than one global setting
   (v0.1330); the night-side coast glow was traced to one frame-wide number and fixed
   (v0.1331); continent-sized cloud sheets now break into fronts and storm arcs (v0.1333
   to v0.1337); the aurora has its own light pass drawn after the clouds, so the cloud
   deck no longer erases it (v0.1382); and daylit clouds are lit through each step of the
   march, so they read white instead of greyer than the desert below (v0.1384). The
   picture is now drawn into a high-dynamic-range scene target, which ended the banding
   in dark gradients, and the ship's rooms have bounce light and sunlight that the home
   itself shades.
   NEXT, in order: the rest of weather-as-a-place (disasters you can see, then
   temperature, pressure and wind as fields); cloud structure (a baked weather field and
   a realistic mix of cloud types); cloud grain at the dusk line. After those, from the
   frame-cost arc: a pipeline cache, a near-tree level-of-detail ladder, and light
   clustering.
3. `[building]` <!-- now_screens monitor --> **In-world screens: the app's pages as touchscreens in the 3D world.**
   SHIPPED (v0.1313 to v0.1325): a wall screen draws the real inventory or tasks page
   (the same page, the same data, not a picture of it) and takes look-and-click, scroll
   and typing; a screens den with six live walls (the great room's east end since
   2026-11-13); an in-game camera post; a purpose-built WebM/AV1/Opus player with
   spatial audio, click-to-pause and a seek bar you can scrub; and the readable web (HTML parsed and drawn by us, no
   JavaScript, no Chromium), off by default, with `data/web/sites.json` recording per
   site whether embedding it has been reviewed, enforced by a placement gate (a site
   whose terms forbid it is never shown, an unreviewed one says so). NEXT: playback
   synchronised between players, and subtitles. Design in
   `docs/design/in-world-screens.md`, `readable-web.md`, `media-player.md`.
4. `[building]` <!-- now_playable games --> **Make the game legible and durable.** An honest assessment against the
   code (`docs/design/playable-assessment-2026-09-19.md`) found eleven loops that close
   end to end, and that what was missing is the layer between the simulation and the
   person. Done since: what you build is saved, and crops, crafts, machines, the mining
   drone and animals catch up by the time you were away; food, water, energy, air and
   body temperature are on the HUD; crop speed is a setting; and built things work (a
   furnace smelts, a bed sleeps the night, a chest holds items). Alongside it, with the
   spaceship chosen first, the ship's life support became real closed loops and the
   body keeps itself warm by a real heat balance. Building became real in September 2026:
   a piece goes in your hands with a see-through ghost, on the ship or a planet's ground;
   what you build is solid and can be taken down again; doors and windows set into walls;
   walls on uneven ground meet the roof; and a roof on three walls keeps the wind off only
   with its open side away from the wind. Remaining: a scripted first run; a second storey,
   which needs standing on what you built; and a fire to keep warm by.
5. `[planned]` <!-- now_people person --> **Populate the ship, and seat a dozen players.** Simple AI inhabitants who
   live their lives in a mothership sector (aggregate population, a derived roster, an
   embodied set only for what you can see, so cost scales with what is visible rather
   than with who lives there), and co-op that seats at least a dozen. Honest gap first:
   nothing in the engine can path an agent around a wall yet, and there is no skeletal
   animation, so a crowd today would be sliding markers. Design in
   `docs/design/crowd-simulation.md` and `docs/design/game-modes.md`.
6. `[planned]` <!-- now_together users --> **Multiplayer co-presence + the character selector**, paused behind the
   graphics arc. Client wiring shipped (v0.472): two players share the VPS world, stream
   position, and see each other as avatars; pending a two-player live test. Remaining:
   nameplates, the world-snapshot prefill, and the CHARACTER LAUNCHER (self-custodial
   LOCAL vs server-authoritative SERVER characters, open / closed / hybrid). Design in
   `docs/design/characters-and-servers.md`.
7. `[next]` <!-- now_by_hand key --> **Operator-held:** sign the published releases (the desktop updater only
   offers signed builds, and v0.1313 onward are unsigned), **GitHub branch + tag
   protection on `main`** (deploy auto-pushes to the live relay with no approval gate),
   and the backup-restore drill.

---

## Survival and self-sufficiency

The heart of the mission: in-game systems that map to real-world systems a person can
actually build, then a parts list to build them, then (last) the app monitoring and
automating the real thing.

- `[done]` <!-- crafting crafting --> The Workshop has more than 400 things to make, from a simple tool
  to a machine for your home. Some you make with your bare hands. Most need a bench, a forge, a stove or
  a sewing machine, and many need a skill that you learn on the way. On the website you can look up how
  each one is made. (v0.329 to v0.333)
- `[done]` <!-- cooking flame --> Cook what you grow; there are about 40 dishes. If you don't eat, you
  get weak. Food goes bad, faster when it is warm, so dry it, can it or put it in a freezer. Unless you
  choose a harder level in Settings, every dish turns out right. Your first home has no stove, so cook
  on the ship's, or get one from its stores. (v0.330)
- `[done]` <!-- gardening leaf --> Plant, water and harvest nearly 200 kinds of plants, almost all of
  them real. Your first home already has some growing. They need water and light, and they take as long
  as real ones: lettuce is ready after 45 days, unless you let time run faster. (v0.331)
- `[done]` <!-- asteroid_mining rocket --> Send a drone from your home to one of three asteroids. One is
  mostly metal, one is stone and one is rich in carbon. The drone needs power, and now and then somebody
  has to look after it. Each trip brings back 85 kilos of rock, and your machines take the rock apart.
  No asteroid lasts forever. (v0.332)
- `[done]` <!-- real_materials box --> Everything you make takes a real amount of material, counted to
  the gram. The machines for it stand under your house. One takes rock apart, others print things from
  metal, plastic or glass, and one takes old things apart so that you can use them again. Metal you
  don't need can go into the ship's next ring.
- `[done]` <!-- skills star --> You get better at what you do. There are 90 skills, and each goes from
  beginner to master. Doing the same thing over and over teaches you less. Reading its guide, or working
  beside somebody who is good at it, teaches you more. New things to make open up as you learn. (v0.340
  to v0.342)
- `[done]` <!-- grow_towers leaf --> Grow salad, beans and herbs in a tower without any soil: the roots
  hang in the air and get a fine spray of water. Your home in the game has such towers. In the app,
  under Life, Home plans, you find the list of real parts for both kinds and how to get each one. We
  have not built one for real yet. (v0.382 to v0.394)
- `[done]` <!-- seeds seed --> Planting takes a seed, and a good harvest gives you two back, so a few
  seeds are enough to go on and on. A poor harvest gives you fewer. You start with lettuce, tomatoes,
  potatoes, beans, carrots and wheat. (v0.398 to v0.399)
- `[done]` <!-- home_designs blueprint --> See what a home needs to make its own power, water and food.
  The app shows one design in four sizes, from one person to a whole colony, with its rooms and a list
  of everything in it. It also says plainly what such a home can't make by itself. You find it under
  Life, Home plans. (v0.379 to v0.380)
- `[done]` <!-- saving save --> The game saves itself every two minutes and when you close it: your
  things, your skills, your home, your garden and your animals. It keeps older copies too, so that you
  can go back. All of it stays on your own computer. Only the spot where you were standing is not kept
  yet. (v0.381)
- `[done]` <!-- ways_to_grow grid --> Food grows in soil, in towers, in trays, on racks and on whole
  fields. Your first home has beds of soil, towers and a rack for mushrooms. Each way of growing is
  written down in a plain text file, so you can change one or add your own. (v0.508 to v0.1367)
- `[done]` <!-- deep_gardening droplet --> A harvest depends on the whole season. Food for the plant,
  light, weeds, insects, illness, damp air and bees all count, with numbers from real farming advice,
  and you can do something about each of them. The garden forgives a lot at first. In Settings you can
  make it as hard as the real thing. (v0.1350 to v0.1378)
- `[building]` <!-- ship_air weather --> Each ring of the ship keeps its own air. The plants make
  oxygen, people and animals breathe it, and machines clean out the rest, as on a real space station.
  Water is caught and used again. The ship helps your home along, so stuffy air is only a warning.
  Choose Realistic in Settings and it makes you tired, and your power has to come from your own panels
  and batteries. Still to do: a home cannot yet grow all the food its people eat.
- `[done]` <!-- time_away moon --> Press E at a bed and the night is over in a few seconds. Build a
  chest, and what you put in is there next time. While the game is closed your plants, machines, drone
  and animals go on, and you never come back hungry because of it. Still to do: the same on a server.
  (v0.1387)
- `[done]` <!-- body_heat heart --> Wind, rain, wet clothes and hard work make you colder or warmer, as
  they really do. You shiver or you sweat, and if you do nothing about it you get ill. Put on a coat, go
  inside or sit by a fire. In Settings you choose whether this is off, forgiving or realistic. You
  notice it most on a planet; aboard the ship the weather is mild. (v0.1388)
- `[building]` <!-- library_guides journal --> The Library teaches real skills in plain words: clean
  water, growing and keeping food, first aid, power, repairs and more. Each guide says where its facts
  come from. Nearly every topic we planned has something to read by now. Still to do: the last few,
  mostly about finding wild food, and a second careful check of most of the others.
- `[planned]` <!-- first_day steps --> A new player already gets first steps to follow: look after
  yourself, eat, plant something, send out the drone, make iron and build a chest. On a server homes are
  not open yet, so there you begin as a guest in the first town's square. If you die, you wake up again
  aboard the ship, and you still have your things unless you chose the realistic way. Still to do:
  arriving on the ship as a story.
- `[future]` <!-- real_home home --> One day this app should help you look after a real home, its solar
  panels, its water and its plants, as it does in the game. Nothing of this is built yet. What you can
  use today are the plans, the lists of parts and the guides in the Library.
- `[future]` <!-- home_sensors network --> A small part that costs a few dollars could tell the app how
  much water is in your tank, how warm it is and how your plants are doing. How it talks to the app
  would be open to all, so anybody could build one. Nothing of this is built yet.
- `[future]` <!-- disasters warning --> The app would know what can happen where you live, a storm, a
  flood or an earthquake, and make a plan with you: what to store, how long your batteries last, who to
  call. That is not built yet. Today the Library has guides about storing water, finding shelter, first
  aid, and helping your neighbors afterwards.
- `[future]` <!-- parts_lists clipboard --> For everything you build in the game, a list of what it
  takes to build it for real: parts to print, to buy, to make or to swap. Today there are lists for a
  whole home and for the growing towers. Still to do: all the other things, and the files for printing
  the parts.

## Identity and privacy

You own your identity and your data. No sign-up, no passwords stored on any server, no tracking. Even the
server operator cannot read your private messages.

- `[done]` <!-- your_key key --> Give yourself a name and your device makes a key, a secret that only
  you have. That key is your account. There is no sign-up, and no server keeps a password of yours. The
  same 24 words open the same account in the app and on the website. It is a new kind of key, made to
  hold even against quantum computers.
- `[done]` <!-- private_messages lock --> Messages, voice messages and files between two people are
  sealed on your device and opened only on theirs. The server can't read them. It knows who a message is
  for, or it could not deliver it, but it doesn't write down who sent it. It keeps a message for 30
  days, unless its owner chose another time. Still to do: writing to somebody on another server, and
  keeping old messages safe even if your key is stolen one day.
- `[done]` <!-- locked_keys shield --> Set a passphrase, and your key is locked on your device until you
  type it. In the app you choose how to open it: with the passphrase every time, with a short PIN, or by
  letting this device remember you. On the website your key lies open in your browser until you choose
  Lock my account in Chat; from then on it locks itself when you close the page.
- `[done]` <!-- recovery_phrase lifebuoy --> When you make your account you get 24 words. Write them on
  paper and keep them safe: they bring your account back on any device. Nobody else can do that for you.
  If you lose your devices and the words too, the account is gone, unless you chose trusted people who
  can help.
- `[done]` <!-- trusted_people users --> Choose a few friends who can help you if you lose everything.
  Each keeps one locked piece of your recovery phrase. On a new device you read them a code, they make
  sure that it is really you, and each sends their piece back. One piece alone is no use to anybody, and
  the server can't read any of them. You find it in Settings, under Account. (v0.1541.0)
- `[done]` <!-- proof check --> There is nothing you need to do for this one. Each time you connect, the
  server asks your app a new question that only your key can answer. So nobody can pass for you, and an
  answer copied from one server is refused by the next.
- `[done]` <!-- signed_updates download --> On a computer, the app installs an update only when the
  signatures on it are right and the file is exactly the one we made. If not, it throws the file away.
  On a phone, an update that carries no signature can still be offered, but then the app says so and
  waits for your yes. A wrong signature is refused everywhere. (v0.418 to v0.421)
- `[done]` <!-- less_kept eye-off --> The server keeps as little about you as it can. It doesn't store
  who sent a private message, or who follows whom. You are not in the public member directory unless you
  switch that on, and the place and the camera are taken out of the photos you send. People on the same
  server can still see your name and what you write in its channels.
- `[planned]` <!-- characters user --> In the game you can make several characters, name them and change how
  they look, then play at home without internet or on a server. What a character gathers is kept on your
  own computer, apart for each server. Still to do: characters that a server looks after, so that nobody
  can cheat there, and taking a character along to another computer.
- `[done]` <!-- second_device phone --> Your phone and your computer can share one account. The first
  one shows a code, under Settings, Account, and the new one scans it or takes it pasted in. After that
  your private messages, your own tasks and your calendar are on both. What comes next for several
  devices is under My devices.
- `[future]` <!-- skill_passport profile --> The idea is a proof of what you can do, signed by people
  who saw you do it. You carry it with you, and anybody can check it, even without internet. It is meant
  for people who have no diplomas or papers. Today you can only keep a list of your skills in your
  profile on the website.
- `[future]` <!-- prove_part eye --> Sometimes you want to prove one thing, for example that you
  finished a course, without showing your name or anything else. Clever mathematics can do that. The
  first pieces are in the server, but there is nothing for you to use yet.

## Communication and federation

Talk, meet, and organize without a gatekeeper. Servers are meeting places, not owners
of your identity, and your identity is portable across all of them.

- `[done]` <!-- chat chat --> Talk in channels, answer somebody, react, pin what matters, and search.
  Send voice messages, pictures and files, or write to one person alone. The people who run a server can
  read its channels, as in most chat programs, but not your private messages or your groups. Still to
  do: opening a whole thread on its own in the app, as the website does.
- `[done]` <!-- web_calls phone-call --> Call somebody from your browser, or meet in a voice room, with
  your camera or your screen. Calls go through the server unless you choose otherwise, so the others
  don't see your network address. A few people at once works best: every device talks to every other
  one, so a very big call gets slow.
- `[done]` <!-- staying_safe shield --> You decide who can reach you, for messages and for calls:
  anyone, friends, only people you pick, or nobody. At the start friends can write to you, and only
  people you tick can call. You can block somebody, and they aren't told, or report them. A parent can
  put these choices behind a PIN. All of it helps, but no setting can promise that you are safe.
  (v0.1465 to v0.1473)
- `[done]` <!-- group_reports block --> When somebody behaves badly in a private group, you choose who
  hears about it: the person who made the group, the people who run the server, or both. Whoever made
  the group can remove them. The person you report isn't told. And the people who run a server can erase
  everything it keeps about a member. (v0.1475.0)
- `[planned]` <!-- hidden_unlock eye-off --> When you share your screen or sit under a camera, somebody
  could see what you type. Today it shows as dots, and the app can remember you on your own device, so
  that you type nothing at all. Still to do: another way to open the app that shows nothing to a camera.
  Which one is not chosen yet.
- `[done]` <!-- groups users --> Make a group and invite people, in the app or on the website. Only its
  members can read it. The messages are sealed on your devices, so the server passes them on without
  reading them, though it does know who the members are. You choose whether new members can read what
  was said before. Somebody you remove can't read what comes after.
- `[done]` <!-- profile_copies copy --> Switch on the public member directory, and your app signs a copy
  of your public profile for the linked servers to keep. If one server disappears, your profile is still
  on the others. What you show only to friends is left out, and switching it off takes the copies away
  again. At the start it is off. (v0.1490.0)
- `[building]` <!-- same_website website --> The website does much of what the app does, and it looks
  and works the same way, so you only learn it once. The menus and most of the pages match by now. Still
  to do: some small things in Chat. The game itself runs only in the app.
- `[building]` <!-- linked_servers federation --> Anyone can run a server of their own, and servers can
  be linked, so that people on both talk in the same room. Two are linked today, united-humanity.us and
  public.guide, and we run both. Whoever runs a server can add another, trust it, pause it or remove it
  with a few presses. Still to do: links with servers that other people run, once we have a careful way
  to check them.
- `[planned]` <!-- groups_alone network --> Today every group lives on one server, and when that server
  is gone, the group stops. The plan is for a group to go on by itself, with the members' own devices
  passing the messages along, and to move to another server when it wants to.
- `[planned]` <!-- everyone globe --> HumanityOS should work for a family without a server, for a
  village with a small one, and for the whole world with many. Today your one account works on every
  server, the app can be on several at once, and anybody can start a server from the app on their
  computer. Still to do: writing privately from one server to another, finding somebody without knowing
  their server, and very large calls.
- `[done]` <!-- voice_rooms mic --> Some channels have a voice room. Step in, from the app or the
  website, and talk with everyone who is there. Speak while you hold a key, or leave your microphone
  open. The app takes out the noise around you, without any AI unless you choose it. The people who run
  the server make the rooms.
- `[next]` <!-- better_voice speaker --> Step into a voice room and talk with whoever is there. You can
  mute yourself, or speak only while you hold a key. On the website you can also turn one person up or
  down, or mute only them. A call between two people carries on when the server restarts. Still to do:
  choosing how loud each person is in the app too.
- `[planned]` <!-- app_video video --> Calls in the app have sound but no picture yet. To see each
  other, or to show your screen, make the call on the website. Still to do: camera and screen in the
  app's own calls.
- `[future]` <!-- live_shows film --> The app's Studio can already send a live picture of its own window
  to a server, and anyone can watch it on the Watch page without signing up. Still to do: sound, and a
  regular show where you can see HumanityOS being made.
- `[done]` <!-- android phone --> HumanityOS runs on Android phones, version 8 or newer. Get it from the
  Download page of the website; it is not in a store yet. You have Chat, calls and nearly all the pages
  a computer has. Only the 3D world needs a computer.
- `[future]` <!-- iphone phone --> There is no iPhone app yet. Apple only lets people put an app on an
  iPhone through its own paid program. That is Apple's rule, not a law. Until then you can use the
  website: open it in Safari, press Share, then Add to Home Screen.

## Everyday life suite

What a person gets from one big provider (mail, files, documents, calls, a calendar, sign-in codes,
forms, photos), built into the app you already use, private by default and with no sign-up.

The gap analysis behind this list, service by service with the evidence and the open alternatives, is
`docs/design/everyday-suite.md` (2026-11-14). The operator: "I guess we need to separate things
between what we can do with the cheap hardware today and what would need millions in funding to
actually work." So everything runnable on today's small servers and people's own computers comes
first, and the last item is what needs real funding.

- `[planned]` <!-- run_a_group building --> Start an organisation in Chat, for a club, a class, a team
  or a small business. You invite the members and say who may do what. Its events stand in everyone's
  calendar, and it has a chat and announcements of its own. Still to do: lists where people sign up,
  shared files, its own tasks, votes with the minutes written down, and flyers to print.
- `[planned]` <!-- shared_calendar calendar --> You have a calendar with reminders and events that
  repeat, and it is the same on all your devices. Only you can read it. When an organisation plans
  something, you can answer Going, Maybe or Can't go. Still to do: opening the calendar that a school or
  an employer sends you, giving yours to others the same way, and inviting one friend.
- `[planned]` <!-- better_files storage --> On a computer the app shows your own folders with small
  pictures, and it can keep a folder the same on all your devices. A server has a shelf of files that
  its members share. Still to do: going back to an older version of any file, sharing a folder with only
  the people you choose, and seeing your photos by day and in albums.
- `[planned]` <!-- open_documents image --> The app opens pictures, videos, sounds and 3D models by
  itself. A PDF or an office document you can send and save, but you need another program to read it.
  Still to do: reading PDFs, documents, sheets and slides right here, in the app and on the website.
- `[planned]` <!-- edit_documents edit --> Today you can write plain notes, and that is all. The plan is
  to write documents and count in sheets inside the app, save them in the usual office formats, and
  print them.
- `[planned]` <!-- write_together link --> Several people write in one document at the same time, and
  everybody sees what the others change. It goes on without internet: when you are back, everything is
  put together. Only the people in the document can read it, not the server. Nothing of this is built
  yet.
- `[planned]` <!-- forms tasklist --> Ask many people the same questions: what to cook, who can help on
  Saturday, how it went. Only the one who asks can read the answers, and people can answer without their
  name. Nothing of this is built yet. For an event you can already answer Going, Maybe or Can't go.
- `[planned]` <!-- shared_notes palette --> You can write notes in the app and on the website, locked on
  your own device. In a browser you can copy them to another browser of yours. Still to do: the same
  notes on all your devices by themselves, notes for a whole group, and a big board to draw on together.
- `[planned]` <!-- family heart --> A parent can already put a device into a protected setup: a PIN
  guards the safety choices, public rooms are hidden, and pictures from strangers are held back. Still
  to do: a group for the family, limits for time spent here, and a map that shows where everybody is to
  the family and nobody else.
- `[future]` <!-- passwords lock --> One locked place for all your passwords and for the codes that some
  websites ask for when you sign in. It has to be very safe, so people from outside will check it before
  anybody is asked to trust it. You will be able to take your passwords out again whenever you like.
  Nothing of this is built yet.
- `[future]` <!-- email chat --> First the app will open the mailbox you already have, so that no server
  of ours keeps your mail. Later a server may give out addresses of its own. Nothing of this is built
  yet, and other mail programs do the job well meanwhile.
- `[future]` <!-- ai_helper robot --> HumanityOS works without any AI, and that stays so. If you want,
  you can already download one that runs on your own Windows computer, and then people in the game
  answer whatever you say to them. Still to do: a helper that answers questions about the app,
  translates messages, and writes down what is said in a call.
- `[future]` <!-- needs_money coin --> Some things can't run on small, cheap servers: email for
  everybody, a safe copy of all your photos, calls to ordinary telephones, a search of the whole
  internet, and games that run on somebody else's computer. They need big machines and people who are
  paid to look after them. When there is money for that, we can begin.

## Governance and economy

Turn groups into cooperatives. Coordinate work, trade fairly, and govern by a
constitution rather than a promise.

- `[done]` <!-- accord journal --> The Humanity Accord says what we promise each other: how people, and
  AIs too, want to live and work together. Read it in the Library, in the app or on the website. It
  belongs to nobody, so anybody may copy it, change it and use it.
- `[done]` <!-- tasks tasklist --> Write down what you want to do, and tick it off when it is done. Your
  own tasks are private and follow you to all your devices. Each server also has a board that everybody
  can see, for the work people do together; on the website its helpers can change it.
- `[done]` <!-- market market --> Say what you have to give or sell, or look for what you need. You
  write to the other person privately and agree between yourselves how to pay; the app takes nothing.
  Afterwards you can leave a review with stars. If you have a shop or offer help, you can put that up
  too. There are no pictures yet: pictures from strangers need somebody who looks after them first.
- `[planned]` <!-- earned_trust star --> People who know your work can speak up for it. On the website
  you can already ask somebody to stand behind one of your skills, and they answer with a press and a
  few words. Still to do: showing what they said, a signature that nobody can fake, and the same in the
  app.
- `[planned]` <!-- group_votes clipboard --> A whole server can already vote. Anyone may propose
  something, and you answer Yes, No or Abstain. Each vote is signed, so nobody can change it afterwards
  and anybody can check the count. Still to do: votes inside a group or an organisation, and putting
  several choices in order.
- `[done]` <!-- giving box --> Give somebody a thing in the game. Hold it out to them and they take it,
  or put it down for whoever comes by. What nobody picks up goes back to you. There is no money in the
  game, and nobody can take anything from you. You choose who may hold things out to you; at the start
  only your friends can.
- `[building]` <!-- vehicles car --> The big printer at the ship's dock makes whole vehicles out of real
  amounts of metal, rubber and glass: cars, trucks, tractors, boats, even a small plane. A finished one
  parks by your home. Press Summon and it drives to you by itself, and you can ride along with the
  camera. Still to do: sitting at the wheel and driving it yourself.
- `[future]` <!-- learning_paths steps --> The Library lists more than 140 things worth learning and
  shows which have a guide. Still to do: a path through them. You learn one thing, somebody who knows it
  sees that you can do it, and the next one opens.
- `[future]` <!-- hours watch --> Help somebody for an hour, and get an hour of help back from anybody
  here, whatever each of you does. A person without money can take part from the first day. Today you
  can offer your help in the Market, but nothing counts the hours yet.
- `[future]` <!-- buy_together wallet --> One small part can be hard to buy, because the shop only sells
  a hundred. Neighbors could share one order. The app already lists what a whole home needs, and which
  parts you could print, make, swap or find. Still to do: where to get each part near you, and the
  shared order.
- `[future]` <!-- mission_pulse chart --> Each server already shows how it is doing: how many people are
  there, how much is said, how many tasks are done. Still to do: adding up all the servers, so that
  everybody can see how we are doing together. Only the totals would travel, never anything about one
  person.
- `[future]` <!-- ai_rules robot --> AIs are welcome here, as long as everybody can see that they are
  one. An AI that says so is not counted in a vote, and people can look up who runs it. Still to do:
  rules that an AI can't step over, and a way for it to ask for a second look when it is sent away.

## The simulation

A 3D educational world where you learn real survival and production skills by doing.
The game teaches the homestead; the homestead is real.

- `[building]` <!-- screens monitor --> A screen on a wall of your home can show any page of the app,
  and it works: look at a button and click. It can also play a video, show somebody's live picture, or
  look through one of the ship's cameras. Still to do: one video that plays at the same moment for
  everyone in the room, and subtitles.
- `[done]` <!-- engine cube --> The program that draws the world and makes everything in it work is our
  own, and anybody may read how it is made. It runs on your computer, with Windows, Linux or on a Mac.
  The game doesn't run in a browser.
- `[done]` <!-- worlds globe --> From the ship you see the Sun, the planets and their moons. The Maps
  page has them too, and goes from a street out to the whole galaxy. Earth, the Moon, Mars and Pluto
  have ground to stand on. For now you only get there with the tools for testing. Still to do: an
  ordinary trip down.
- `[done]` <!-- sandbox hammer --> It all works together. The drone brings rock, your machines turn it
  into parts, and you build, grow food, cook, sleep and get better at it. Play the normal way, where you
  have to make what you need, or choose Creative, where everything is free. There is no money in the
  game.
- `[done]` <!-- one_look palette --> The app and the website have nearly the same pages, in the same
  four corners: Life, System, Game and Chat. Once you know one, you know the other. If you don't like
  the colors, change them on the Theme page.
- `[done]` <!-- build_inside house --> Press B in your own home and see it from above. Move the walls,
  draw new ones, put in doors, windows, stairs and machines, and undo what you don't like. Walls cost
  nothing. Your plot always keeps its size. Still to do: showing your changes to the others on a server,
  who still see the plain home. (v0.463 to v0.471)
- `[planned]` <!-- strength tool --> The sums that tell whether a building stands or falls are written
  and tested, but the game doesn't use them yet, so a wall never cracks. The plan is that a bad roof
  really comes down, and you learn how to build one that holds.
- `[done]` <!-- better_builder wrench --> Put walls where you like, at any angle and from many
  materials. Doors can swing, slide, turn or fold. Copy a thing, take a step back, and see how long and
  how high everything is. In the Workshop you also find walls, roofs and more to build in the world
  itself, from materials you made. Still to do: locks that really keep somebody out. (v0.532 to v0.603)
- `[done]` <!-- stairs arrow-both --> Put stairs, ramps, ladders or a lift in your home, and walk, climb
  or ride. There is also an arch that takes you straight to its twin somewhere else. You can lay tracks
  and roads as well, but nothing drives on them yet. (v0.583 to v0.592)
- `[done]` <!-- home_power bolt --> Your home gets its power from the ship and keeps some in a battery.
  You can also make solar panels, a small windmill or a generator. When there isn't enough, the least
  important machines stop first. Choose Realistic in Settings, and you live on the power you make
  yourself. (v0.437 to v0.606)
- `[done]` <!-- pipes link --> Power, water and air go through lines, and you can lay them from machine
  to machine. A cable that is too thin for the job is pointed out to you. When the power fails, the
  pumps stop and the tank runs empty. Still to do: in your first home many machines still work without
  their lines. (v0.604 to v0.628)
- `[building]` <!-- mothership rocket --> You live aboard a ship nearly seven kilometres long. Two great
  rings turn, and that holds you to the floor as the Earth does. There is room for more than 30,000
  homes. You can walk the streets, ride the tram under Main Street, or fly round the outside and come
  back. Still to do: more places to visit, and a way across to the other ring.
- `[next]` <!-- together users --> Play on a server and you meet the other people who are there. You see
  them walk about, and it is the same time of day for everyone. For now everybody sees your name over
  your head. Still to do: choosing who sees your name, trying it with many people at once, and mending
  what we find.
- `[planned]` <!-- walk_up person --> Walk up to a thing and press E. Doors, lifts, beds, chests,
  animals, vehicles, machines and people all answer. Still to do: starting your work at the bench itself
  instead of on the Workshop page, and somebody who shows you how it is done.
- `[done]` <!-- real_or_game door --> The app keeps your real life and the game apart. Life and Stuff
  are about your real days and the things you own; the game waits behind Game, and nothing you do there
  touches the rest.
- `[future]` <!-- one_crew heart --> A way to play where the ship only goes on if everyone looks after
  it: the air, the water, the power and the food. Today people on a server already share one ship and
  defend it together, but it never fails because nobody cared. Still to do: a ship that can, for those
  who choose it.
- `[future]` <!-- sage info --> On a server you can already talk to members of the crew. Press E, and
  they tell you about their work, the ship's stores or the way to a place. Still to do: one teacher who
  knows how far you are, explains things and shows you how. It will work without any AI.
- `[future]` <!-- ten_billion building --> What would it take to give everybody on Earth a home like
  yours? The first sums speak of thousands of ships like this one. Still to do: finding out how much
  food, water and power so many people need, and how they would like to live there.
- `[future]` <!-- give_and_take chart --> On a server the app writes down what you use and what you
  give: meals, power and materials. There are no prices, and the others can't see yours. Still to do:
  the same for everyone aboard together, and trips away from the ship that bring back what it needs.
- `[future]` <!-- arena games --> A place to practice shooting and to compete, as a simulation in which
  nobody is hurt. It is not built yet. Today you can take part in drills against attackers, which hurt
  nobody either. A server can also allow people to fight each other, but never in a home.
- `[future]` <!-- opponents games --> Attackers on the ship already find their way around walls and
  through open doors, but they always follow the same rules. The plan is for computer players that learn
  by playing against each other, so that they can surprise you. This work has not begun.
- `[future]` <!-- more_world compass --> There is always more to add: places to go, people to meet,
  animals, work, and things that change each other. Today there is a town where people live through
  their day, with weather, farm animals and vehicles, and about twenty tasks to follow. This one is
  never finished.
- `[future]` <!-- looks_real image --> The ground on Earth is made from photos of real grass, earth,
  rock and sand. Your feet leave marks in snow and wet ground, and the grass bends out of your way.
  Still to do: surfaces that never repeat, and the same close look on the other worlds. The aim is that
  you forget it is drawn.
- `[future]` <!-- real_places map --> The whole Earth is there, with its real mountains and its real
  colors, but only roughly. In two places near Seattle, in the United States, you also find the real
  coast, roads and buildings. Still to do: the rest of the world, the place where you live, and an
  ordinary way down to it.
- `[future]` <!-- vr eye --> Put on a headset and stand in the world yourself. Nothing of this is built
  yet. You will never need a headset, though: everything has to work with a screen too.

## Accessibility and onboarding

The mission requires that anyone, of any age or background or ability, can use this.
This layer is not optional.

- `[done]` <!-- easy_eyes eye --> Make the letters bigger, choose stronger contrast, put more space
  between the lines, or stop things from moving. If you don't see some colors well, choose colors for
  maps and charts that stay apart. You find these on the Theme page and in Settings, in the app and on
  the website.
- `[done]` <!-- word_list info --> A hard word on the website is underlined. Point at it and a small
  card says in plain words what it means. More than 850 words are explained, and the Library has them
  all as a dictionary. Not every hard word is marked yet.
- `[done]` <!-- languages translate --> The app speaks English, and nearly all of it Chinese and
  Spanish. In Bengali, Filipino, Hindi, Ilocano, Indonesian and Portuguese it has the parts you meet
  first, about a fifth of everything. French, Japanese and Turkish have only begun. What is missing
  shows in English. An AI made these translations, and people who grew up with the languages have not
  checked them all yet, so tell us when something sounds wrong.
- `[done]` <!-- big_picture clipboard --> The Mission page says in a minute what HumanityOS is for, what
  it protects and how we want to get there. It has buttons to begin with, and it shows how many people
  are on this server and what gets done.
- `[done]` <!-- start_guides journal --> There are three guides for getting started: one for
  everybody, one for people who want to run a server for their community, and one for AIs that take
  part. Pick yours and start at the top.
- `[building]` <!-- hints info --> Rest the mouse on something you can press and a short line says what
  it does. Most of the app has these lines now, and no new button is added without one. Still to do: the
  last few hundred.
- `[done]` <!-- first_minutes play --> The first time you open the app, a short tour takes you along:
  write down your 24 words, say hello, take your first steps in the world, and see where to find help.
  You can stop at any time and go on later. On the website you start it yourself. (v0.1544.0)
- `[planned]` <!-- more_languages translate --> Next come the rest of the languages that have begun,
  then Arabic, Russian, German and Swahili, and then many more. For each new one we begin with a small
  set of the words that matter most. If you speak one of them, you can help.
- `[done]` <!-- app_words search --> A hard word in the app is underlined. Point at it and a small card
  says in plain words what it means, the same as on the website. Not every hard word is marked yet.
  (v0.1544.0)
- `[planned]` <!-- open_to_all person --> Everybody should be able to use every page, also without
  seeing well, hearing well or holding a mouse. We went through all of it once and mended much of what
  we found. Still to do: the rest of that list, and above all the app itself, which the programs that
  read a screen aloud to blind people can't read yet.
- `[future]` <!-- make_a_thing plus --> The plants, recipes and much more are plain text files. You can
  already open them in the app, change them and put the old version back. Still to do: a form to fill
  in, so that anybody can add a plant from their own garden, a recipe or a lesson without touching such
  a file.
- `[future]` <!-- survival_book lifebuoy --> The Library comes with the app on your computer, so you can
  read about water, food, shelter and first aid without internet. Still to do: printing it as a book,
  sums that tell you how much water, food or land you need, and a second careful check of the guides
  where a mistake could hurt somebody.

## Infrastructure and sovereignty

The platform must survive disasters, censorship, and the maintainer stepping away.
Every operator gets the same sovereignty tools, not just the original.

- `[done]` <!-- one_program apps --> The app on your computer is a server as well. Press Start node, and
  your family or your club can meet on your own computer while the app is open. The same program also
  runs on servers that have no screen.
- `[done]` <!-- heals_itself refresh --> A server looks after itself. Every two minutes a small helper
  asks whether it still answers, and starts it again if not. If its data is damaged, it goes back to the
  newest good copy. It can also send its owner a message when something is wrong.
- `[done]` <!-- abuse block --> Nobody can send more than a certain number of messages at once, and for
  newcomers the limit is lower. When a server is flooded, new devices first have to solve a small
  puzzle, and there is always room for the members. Who goes on attacking is shut out for a while. The
  owner can change all this in the app.
- `[done]` <!-- two_homes download --> The program is kept in two places, on GitHub and on our own
  server. When a download from GitHub fails, the app gets the file from ours. The code is copied too, so
  it can't disappear together with one company.
- `[done]` <!-- update_check check --> The app looks for a new version when it starts and every hour
  after that. It checks that the file is really ours and uses it the next time you open the app. You can
  also have it ask you first, or never look at all. If a new version gives you trouble, go back to an
  older one, under Settings, Updates. (v0.470)
- `[done]` <!-- parts_checked search --> We build with parts that other people made, as everybody does.
  Every day, and at every change, these parts are compared with public lists of known weak spots. When
  one of them is on a list, we see it at once and can mend it. (v0.470)
- `[building]` <!-- run_from_app ops --> Running a server should not take a computer expert. Its owner
  can look after members, answer reports, link other servers and make backups in the app, by pressing
  buttons, and can do many of these things on the website too. Still to do: about twenty jobs that still
  have to be typed as commands. The app lists them, so nobody has to guess.
- `[future]` <!-- many_sites website --> Today one server shows one website, and its owner can give it a
  front page of their own. The plan is for one server to show several websites, each with its own look,
  and to set them up with buttons in the app.
- `[planned]` <!-- big_files upload --> Send a big file in a private message, and it goes from your
  device to theirs while you are both online, once they say yes. You can pause it, and after a break it
  goes on where it stopped. The server doesn't keep it. Still to do: a group that passes a file around
  among its members, and videos shared by the people who watch them.
- `[planned]` <!-- my_devices server --> Your tasks and your calendar are the same on all your devices,
  and a computer can keep a folder the same on your other computers. Still to do: one page that shows
  all your devices and how they are doing, and devices that keep copies for each other, so that you lose
  nothing when one breaks.
- `[done]` <!-- live_backup storage --> The owner of a server can have every change copied within
  seconds to another place: a folder, rented storage or another server. The copies are sealed, so
  whoever keeps them can't read them. A button tries out whether they really work. Our own two servers
  keep each other's copies. Still to do: a button for going back; today that is a typed command.
  (v0.1544.0)
- `[planned]` <!-- guarded_code lock --> Nobody can wipe out the history of the program's code any more,
  not even its owner. Still to do: taking only changes that carry a signature, and a second look before
  a change reaches the servers.
- `[planned]` <!-- in_background bell --> On a computer, HumanityOS has a small icon beside the clock.
  From there you open Chat in a small window or start the game. If you switch it on in Settings,
  messages reach you while the big window is closed. Still to do: the same for calls, reminders, your
  shared folders and a server's copies.
- `[planned]` <!-- your_gear settings --> Every mouse and keyboard wants a program of its own. The plan
  is one page for all of them: see what is plugged in, find out whether it is broken, change what the
  buttons do, and take all that along to your next one. Nothing of this is built yet. Today you can
  change the keys of the game.
- `[future]` <!-- between_planets globe --> A message to Mars takes many minutes, and every two years
  the Sun stands in the way for about two weeks. A program that can wait that long also works where the
  network on Earth is bad. Today a private message that you write without a connection waits and leaves
  by itself later. Still to do: the same patience for everything else.
- `[future]` <!-- by_hand box --> Where there is no internet, things can still travel: on a memory stick
  in somebody's pocket, as a picture to scan, or by radio. The plan is one packet that holds messages,
  people and guides, and that any device can open and check. Today you can carry only single things this
  way, for example your account or a note.
- `[future]` <!-- hand_over heart --> Who looks after your account, your group or your server when you
  no longer can? The owner of a server or an organisation can already hand it on, as long as they are
  there to do it. Your trusted people can help you get back in. Still to do: handing things on to people
  you chose when you are no longer there.
- `[future]` <!-- radio network --> Small, cheap radios can pass short messages from one to the next
  over many kilometres, with no network in between. HumanityOS should be able to use them. Some code is
  written, but there is nothing to use yet: we first need the radios to try it out.
- `[future]` <!-- more_shops download --> Today you get HumanityOS from the Download page, for Windows,
  Mac, Linux and Android. Still to do: putting it in the places where people already look for programs.
  That makes it easier to find, and harder to take away.

---

## Recently shipped

Newest first. This lists milestones, not every release (the project is past v0.1388
with more than 1,300 tagged releases); for the granular per-release history see
`docs/history/`, the release notes, and `git log`.

- `v0.1465.0` to `v0.1473.0` Safety tools on both clients: safe-by-default "who can reach
  me" with a tick per friend, Block, reports the admins can check, help lines for a child or
  someone in danger, warnings and a recovery-phrase guard, calls through the server so no one
  sees your address, and a protected setup a parent can lock with a PIN. Started after the
  operator asked for tools that let people protect themselves, and a mode for children.
- `v0.1388.0` Your body keeps itself warm: a real heat balance (the Gagge two-node
  model) with clothing, wind, humidity, wet clothes, sweating and shivering, in
  Forgiving and Realistic modes. Before it, stepping outside at 15 C made you
  hypothermic in 4.5 seconds.
- `v0.1387.0` Built beds sleep the night and built chests hold items; the Barn's
  machines, the mining drone and livestock catch up while you are away; two new
  Library guides, Growing Mushrooms and Testing and Correcting Soil, each checked claim
  by claim by an independent pass.
- `v0.1384.0` Clouds lit through each step of the march, so a daylit deck reads white
  again; batteries carry the home through the night; solar and wind counted at the
  home's real site.
- `v0.1382.0` The aurora gets its own light pass after the clouds, so the cloud deck no
  longer erases it; and 14 app pages that rendered wrong in their snapshots were fixed
  (sliders with no rail, near-black bold labels, a cut-off Send button, overlaps).
- `v0.1377.0` The ship's closed loops: air handlers return the crops' water to the
  tanks, and carbon dioxide and oxygen are a mass balance, in Station-supplied and
  Realistic modes; mushroom yields sourced (the old figure was about seven times high).
- `v0.1376.0` Video screens start muted, with an Unmute button, and an instance a
  script launches opens no audio device (a 440 Hz demo tone had played on every boot).
- `v0.1374.0` An over-wide borrow between threads in the AV1 decoder (rav1d 1.1.0),
  undefined behaviour even though no pixel was ever wrong, fixed in a vendored copy; it
  had been aborting the test run now and then.

- `v0.1326.0` The orbital cloud static is fixed: cloud edges now widen with the sample
  footprint, so an edge seen from orbit stops being a per-pixel coin flip. Verified
  clean at 873 km with the near ground and the 12 km approach unharmed.
- `v0.1325.0` A seek bar on the in-world video screen: click to jump, drag to scrub,
  works while paused, with a readable clock. Proven on a two-hour film on a wall.
- `v0.1324.0` The furniture stops being a doll's house. A machine's model is now scaled
  to the size its data declares, which also exposed four pieces whose declared size
  described the thing they were named after rather than the model they are.
- `v0.1323.0` Pressing Play threw the player onto the Profile page for two releases. The
  bedroom mirror is a real profile screen, in-world screens draw real pages against the
  same state as the main UI, and that page navigated the app back out of the world. A
  page draw may no longer steer the app, and a gate now walks the shipped home to prove
  it.
- `v0.1322.0` **Downloaded builds contain their art.** The release workflow had never
  copied the 3D models or textures, so every download ever published rendered the world
  as untextured boxes; only a build run from a source checkout looked right. Also in the
  same release: boot time 16.8 s to 9.1 s, the starting home rebuilt from one open hall
  into 23 rooms, and two character stations that had never actually worked.
- `v0.1313.0` In-world screens, rungs 1, 2 and 4: a second egui context rendered
  into a texture that an unlit material samples, so a wall shows the real inventory
  page and takes clicks; screens as machine defs with a scheme-prefixed source; the
  console room and rooms that take their zone's name; plus the video decoder core
  (WebM, AV1, Opus, pure Rust) and the readable-web core with `data/web/sites.json`.
- `v0.924-v0.930` Dev tooling + perf: megashader hot-reload (edit `pbr_simple.wgsl`
  live, no rebuild), threaded terrain builds, parked-selection skip, async sky-sphere
  builds + linear amortized cache shrink (the multi-second departure hang is dead), the
  3D visual-regression + perf sweeps, and the frame-lock proximity auto-switch (fly
  Moon-to-Earth and re-entry engages).
- `v0.915-v0.923` Rendering realism loop: sun-disc transmittance, aerial perspective,
  three-tier exposure calibration (killed the washed sky + the grazing-white water),
  depth-baked shorelines, a mipped ocean-wave texture (no more zebra/moire), synthesized
  Moon/Mars/Pluto cratered terrain, geomorph LOD crossfades, god rays that respect
  planetary occlusion, planet-frame momentum on liftoff, and vegetation LOD stage 1.
- `v0.874-v0.901` The planet marathon: chunked-LOD Earth at true 1 m scale with live
  NASA weather, seven cloud families, Gerstner oceans, planet-fixed vegetation, god rays,
  cloud ground shadows, SSAO, and the first real sun shadow map.
- `v0.639-v0.873` Everyday-use features: storage chooser + portable mode, in-app file
  browser, chat daily-use parity (saved servers, unread, voice calls, markdown), machine
  cards, typed containers, the economy phase-2 kit->factory->drone chain, and ground
  textures.
- `v0.638` M2c: mothership zone interior population -- residential zones clone the
  player's home into every slot; every other zone type gets a generic tiled filler
  tinted by its zone colour; two new zone types (armory, arena).
- `v0.637` M2b: animated rail cars -- a box car animates along each rail edge in build
  mode so the rail graph reads as a living transit line, not static topology.
- `v0.636` Viewport hide-per-type: a Hide/Show toggle beside Lock in each object-browser
  group header, decluttering the busy construction editor.
- `v0.635` Superstructure M2: the rail node graph -- a multi-stop rail line (mirrors the
  road graph), `HomeStructure` gains `rail_nodes` / `rail_edges`.
- `v0.634` Zone interactivity (completes superstructure M1): zones are first-class
  gizmo objects -- click / drag / duplicate, like machines and nodes.
- `v0.633` Machine rotation (yaw): a placed machine can rotate about Y to face a chosen
  direction.
- `v0.632` Conduit node tiers + service-entrance grid-tie: a conduit node's detail panel
  sets its tier (Main / Sub / Subsub) in the trunk hierarchy.
- `v0.631` Mothership superstructure M1: the zone primitive -- a labelled bounded volume
  (the macro analogue of a room), data-driven zone types.
- `v0.630` Grid S2: per-utility usage meters + a home self-sufficiency fraction (power /
  water / data generation vs demand).
- `v0.629` Build-editor Phase 2 (viewport pipe-graph) + the mothership-superstructure
  design doc; the autonomous loop-mode build run engaged.
- `v0.628` Grid S1 first step: pipes terminate at port nodes instead of a generic floor
  anchor.
- `v0.627` Port-node gizmo redesign (a real node with cardinal arrows, colour-coded by
  utility) + the grid-hierarchy vision doc.
- `v0.626` Construction viewport-first push, Phase 1: clickable pipes, per-conduit
  gizmos, decluttered auto-routing.
- `v0.625` Viewport drag-to-connect: wiring becomes a 3D gesture (select a machine, its
  ports render as coloured handles) instead of panel dropdowns.
- `v0.624` Root-cause fix for the v0.623 cistern-cap winding bug (both end caps were
  wound inward) plus a toolchain-recovery detour.
- `v0.623` Conduit flow-viz refinement + a build-editor click-footgun fix, addressing 7
  operator items on the v0.622 flow visualization.
- `v0.622` Build-editor: conduit FLOW VISUALIZATION -- emissive colour-coded spheres flow
  along each pipe so you can read where connections go + which utility (legible in the dark).
  Plus the multi-modal detection/sensing vision captured in docs/design/detection-sensing.md.
- `v0.621` Telecom Stage 2: data routing -- machines demand internet (Mbps), a data
  connection picks its medium (Cat6 / fibre / WiFi) in the editor, and a Data-links
  buildability check sizes bandwidth + range (its wireless-RF-near-a-grow caution was removed
  2026-09-27 with the crop harm below).
- `v0.620` Telecom consequence: a powered WiFi router's RF HARMED the grow -- the
  FarmingSystem drained crop health by the home RF level. REMOVED 2026-09-27 by the
  operator's decision ("We'll assume no wi-fi crop harm at this time"), on the evidence in
  docs/reference/findings/2026-09-27-wifi-and-plants.md.
- `v0.619` Telecom / internet utility Stage 1: real data media (Cat6 ethernet, fibre,
  WiFi) with bandwidth / range / latency / RF-emission tradeoffs + a link-physics check.
  Next: emissions become enemy/player detection signatures + pheromones.
- `v0.618` Air life-support Stage 2: occupancy + a powered air recycler -- cut the power
  and the scrubbers stop, O2 falls, and the player suffocates (power -> air -> Vitals).
  All three life-support utilities (energy, water, air) now have real consequences.
- `v0.612 to v0.617` Build-editor backlog (multi-select, snap guides, lock-per-type), the
  cable picker + superconductor bulk-upgrade, a CI-lint fix, and AIR life-support Stage 1
  (the AtmosphereSystem is live: a sealed home air space + a Live air Home-page card).
- `v0.611` Water to food: the FarmingSystem reads the live cistern level -- a dry cistern
  stops auto-irrigation and the garden wilts, completing power to water to food (cut the
  power, the pump stops, the cistern drains, then days later the crops die).
- `v0.610` Water sim fix (adversarial review): the seed home now actually fills when
  powered + drains when cut (the pump was over-modelled; the towers were inert islands).
- `v0.608` Live water / plumbing sim coupled to power: cisterns store, powered pumps +
  purifiers fill them, fixtures draw, all per pipe island -- and cutting the power stops
  the water (the first power -> water consequence chain). Shown live on the Home page.
- `v0.604 to v0.607` Utility wiring: real copper-cable physics + a conduit registry,
  machine IN / OUT ports, the Conduits + Power-circuit buildability checks, a physically
  wired seed home, and runtime per-island power-flow gating (no magic transmission).
- `v0.583 to v0.603` Structural pieces (stairs, ramps, ladders, elevators, teleporters,
  train rail, decks, roads as a curved node graph) plus build-editor polish: a unified
  object browser, move / duplicate gizmos, a wall wireframe + dimension overlay.
- `v0.532 to v0.582` The home-construction rebuild: a fixed box plus interior walls
  (rooms emerge by flood-fill), wall materials / thickness / layers, mitred corners,
  doors / windows / locks / lights, the construction console, and live JSON introspection.
- `v0.512 to v0.517` The nested-container spatial inventory (person to pocket to wallet).
- `v0.601` Crash-safe logging: every log line tees to disk plus a panic hook, so a
  windowed crash leaves its cause in the app data logs folder.
- `v0.473` Battery state-of-charge: the home's battery banks now charge and discharge
  with the day/night solar swing, with a live HUD readout (so "autonomy" is a draining
  number, not a static string).
- `v0.472` Multiplayer co-presence: the client joins the relay's shared world over the
  existing socket, streams its position, and renders other players as moving avatars
  (the relay half was already done). Needs a two-player VPS test to confirm.
- `v0.471` Multistory editor (level-aware adjacency), the structural de-risk spike, and
  the web accessibility modes wired into every page.
- `v0.470` First `cargo audit` on the cadence (TLS advisories patched) and the
  release-signing pipeline verified end to end with a `check-signing` health gate.
- `v0.469` Website parity: the landing became the app Mission Dashboard, the header
  mirrors the app nav, the service worker went network-first, plus openings as placed
  objects in the construction editor.
- `v0.463 to v0.468` The construction editor arc: top-down plan, 3D astral camera and
  room grab, the three-column editor, and the door/window slide gizmo.
- `v0.437` Live home sim, increment 1: machines spawn as ECS entities and a live power
  budget (solar + electrical) drives a HUD readout.
- `v0.422` Vault-sync anti-replay; release signing activated and independently verified.
- `v0.421` Release signing ACTIVATED: hybrid Ed25519 + Dilithium3, fail-closed updater.
- `v0.420` Security sprint: relay rate limits, per-author object quotas, gossip-flood
  caps.
- `v0.418 to v0.419` Signed-manifest auto-updater and signed local-build launcher.
- `v0.416` The relay-build fix (CI had been red for 25 releases) plus retired-page
  cleanup.
- `v0.409 to v0.414` The universal nested-expandable widget, inline item cards, and
  Mining and places on universal rows.
- `v0.400 to v0.404` The inventory one-panel spreadsheet redesign.
- `v0.398 to v0.399` The seed economy loop.
- `v0.382 to v0.394` Aeroponic towers, end to end.
- `v0.379 to v0.381` Homestead designs and the first working save and load.
- `v0.329 to v0.342` The gameplay-loop arc: the full survival, production, and
  progression sandbox.

---

## How this roadmap stays honest

- **It is the to-do list.** Maintainers pull the next item from "Right now." When scope
  shifts, this file is updated in the same change, and the website re-renders from it.
- **Status tags are kept truthful.** `[done]` means shipped and live, not "coded but
  not deployed." If something regresses, its tag moves back. We would rather under-claim.
- **The website mirrors this file** via `scripts/roadmap-to-json.js` (which generates
  `data/roadmap.json`) and `web/pages/roadmap-app.js` (which renders it). Edit this
  file, regenerate, and everyone sees the change.
- **Want something on here?** Open an issue or a discussion, or (for contributors)
  propose an edit to this file. The roadmap is CC BY-SA 4.0 like the rest of the docs.
