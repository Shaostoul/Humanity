# HumanityOS on one page

**The whole project in one read: what it is, why it exists, every part and how the parts fit, and
where it stands.** Written for anyone who wants the full picture before the detail: a newcomer, a
partner, a reviewer, a contributor or an AI. Each section ends with the document that holds the
detail. Checked against the repository on 2026-12-17 (the ship's stores and the languages on
2026-12-26); when a part changes enough that a line here is
wrong, fix the line in the same change.

## In one paragraph

HumanityOS is one free app with two halves. One half is everyday tools for real life: private chat
and calls, tasks, a calendar, notes, files, a marketplace, organisations, votes, and a library of
practical knowledge (growing food, clean water, power, first aid, making and repair). The other half
is a 3D game set aboard a colony ship, where you keep a home alive by growing food, running its water
and power and fixing what breaks, on the same rules and real-world numbers, so what you practise in
the game works where you really live. It needs no sign-up, stores no passwords on any server, shows
no ads and has no owner, and all of it is open source. It runs on Windows, Linux and macOS, as an
Android app (in testing), and in any web browser at https://united-humanity.us.

## Why it exists

The mission is to end poverty and unite humanity, by giving every person (and every AI) free tools
to meet their own needs: water, energy, food, shelter, knowledge and a voice. It is not a startup
and has nothing for sale. The reasoning is practical: a household that can meet part of its own
needs is harder to price out of its own life, and a street of such households gets through a bad
month together instead of failing one by one. HumanityOS teaches those skills for free and gives
people the tools to organise around them.

It began as Project Universe in January 2019 and was renamed HumanityOS on 1 January 2026.

More: [How HumanityOS Helps](/library#how-humanityos-helps) (the case, for a person, a
neighbourhood and a nation) and [Humanity's Mission](/library#humanitys-mission) (the thinking
under it).

## The idea that shapes everything: two realities

Every domain exists twice: once as a real-life tool and once as a game system. The app's pages are
your real life, always. The game is a place you walk into through **Game**, and stepping out puts
you back in your life. There is no switch between the two; where you are is the boundary. The game
exists to teach: it is the safe place to practise, with the same crop model, the same water and
power arithmetic and the same skills that the Library teaches for your real garden, rain barrel and
power bill.

More: [two-realities.md](/library#two-realities).

## Your real life: the app

About forty pages, in the desktop app and mirrored on the website.

| Part | What it gives you |
|---|---|
| Talk | Chat rooms on servers, end-to-end encrypted private messages, voice and video calls, voice rooms, voice messages, notifications |
| Organise | Tasks, a calendar, notes, your files on your own computer and on a server |
| Your things | Stuff (what you own, how many and where, encrypted on your device), the Market (signed listings of real things; it introduces buyers and sellers and never touches the money), an optional Wallet kept apart from your identity |
| Community | Organisations with members, roles and a signed log of changes; proposals and signed votes on a server's Governance page; the Laws page (the laws where you live, jurisdiction inside jurisdiction) |
| Learn | The Library (well over a hundred practical guides on food, water, shelter, power, first aid, making and repair, plus the Humanity Accord and the project's own documents), How-to, and a dictionary that explains any marked word on every page |
| Safety | Blocking (which also hides a blocked person in the game), reports, choosing who can find you, hide and keep |
| Make and watch | Music, Studio (go live), Watch, and Apps (a games library and HumanityOS's own tools) |
| AI, if you want it | Nothing is installed by default. Each AI model is a download you choose, and every feature that can use one also works without it |

On a computer, HumanityOS runs as two programs: the game, and a small helper in the background
whose icon sits beside the clock. The helper keeps you connected and brings your notices while the
game is closed, if you choose, and its menu plays the game, opens Chat, locks or unlocks your
identity, mutes everything for a while, or quits. More:
[The icon beside the clock](/library#the-icon-beside-the-clock).

More: [Every Page of HumanityOS](/library#every-page), and the registry [PAGES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/PAGES.md).

## The game: a home aboard a colony ship

**The setting.** Centuries from now, humanity is one people, and a fleet of motherships travels
between the stars: cities whose spinning drums give Earth's weight at the rim. Every home aboard is
an Earth homestead, with real crops in real soil, real water, real power and real repairs. You are
crew, and you help in whatever way you enjoy. More: [The Fleet](/library#the-fleet) and
[What Is Made Up in This Game](/library#what-is-made-up-in-this-game).

**What you do.** About ninety activities, each a hands-on way to meet a need: farming (one crop
model grows every crop), keeping animals, cooking, crafting, building, wiring and plumbing a
home, driving ground vehicles, looking after your body (its vitals on real-scale meters), training
90 skills in 11 families, and survival quests that teach the real procedure. None is compulsory: you
can take what you need from the ship's stores instead, automate it, share it with a group, or let it
run in the background. There is no money in the game: nothing has a price, and what you do not need
you give back.
More: [activities.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/activities.md).

**The world.** A real solar system with every body at its true position, and Earth at true scale
from orbit down to the ground, with live weather and volumetric clouds. The rule is realistic-first:
build the technique a game released around 2030 would use, never a throwaway look-alike.

**How it plays.** Alone and offline with saves on your computer, or with others through any
HumanityOS server. The rule for every deep system is two modes: full realism, and a simplified mode
that general play uses by default. It is moddable with a text editor: the rules, numbers and key
bindings live in plain text files that Notepad can open and change.

**Being built now.** A generator that builds colony ships of every size from a short description,
which will replace today's hand-placed placeholder world, and the minimum home that fits its plots.
More: [ship-generator.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/ship-generator.md) and
[mothership-master-plan.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/mothership-master-plan.md).

## Your identity and privacy

- **Your account is a key made on your own device.** No sign-up, and no passwords stored on any
  server. A 24-word recovery phrase restores it on any device, and people you trust can each hold a
  piece of it for the day the phrase is lost too.
- **Post-quantum cryptography.** Your identity signs with ML-DSA-65 (FIPS 204). Private messages
  are sealed with ML-KEM-768 (FIPS 203) and AES-256-GCM: the server cannot read them, does not
  record who sent a direct message, and deletes direct messages after 30 days by default, read or
  not. Your message history lives encrypted on your device.
- **Private things stay private.** Your body measurements, the private notes on your profile and the
  list of things you own never go to a server. The desktop app keeps them encrypted; the website
  keeps the profile's in your browser, not encrypted yet. What you write on the Notes page leaves
  your device only sealed: to your own other devices, or in a backup you make.
- **No tracking.** No analytics, no tracking pixels, and no IP address column in the server's
  database.
- **Keys come from people, not servers.** Anything sealed to you uses the key on your own signed
  key card, never a key from a server's list.

More: [What Is Protected, and What Is Not](/library#what-is-protected),
[identity.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/identity.md), and every algorithm in
[cryptography.md](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/cryptography.md).

## No owner: servers and federation

- **Anyone can run a server.** The server is HumanityOS itself, run without a window
  (`HumanityOS --headless`), and the guide assumes no prior experience:
  [SELF-HOSTING.md](/library#self-hosting).
- **Your identity works on every server**, and servers federate: they connect to each other and
  carry the channels they share and each person's signed profile. Two run today, united-humanity.us and public.guide.
- **The Humanity Accord** is the voluntary set of principles a server can adopt:
  [the Accord](/library#humanity-accord).
- **The code does not depend on one company.** It lives on GitHub and on the project's own server,
  https://git.united-humanity.us, which copies every change by itself.

## How decisions are made

- **In the app:** a server's members put up proposals and vote with signed votes on its Governance
  page; organisations keep a signed record of their members and roles (votes inside an organisation
  are designed, not built yet).
- **In the project:** one human maintainer, Shaostoul, builds it in public with an AI, Claude. Every
  change is in the public git history, and the public roadmap is the to-do list itself. AI
  participants follow the same rules as people, with no extra authority, and anyone may refuse to
  deal with an AI.

## How it is built

- **One program.** A Rust workspace compiles into one executable that is both the desktop app and
  the server: its own renderer on wgpu, the interface in egui, the simulation as an entity
  component system. More: [the crate cards](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/README.md) and
  [frame-loop.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/frame-loop.md).
- **The website mirrors the desktop app.** Plain HTML and JavaScript with no build step; the desktop
  app is the source of truth for every pattern.
- **Data, not code.** Anything that can exist more than once (crops, recipes, machines, skills,
  planets, homes) is a data file under `data/`, so adding one is a text edit and a mod is an edit
  there. More: [infinite-of-x.md](/library#infinite-of-x).
- **One source of words.** The words on every screen come from one file, `data/i18n/en.json`, and the
  longer texts (the dictionary, the how-tos, the Library) from data files beside it, so the app can
  be translated. AI has translated nearly all of the app into Simplified Chinese and Spanish, and what
  somebody new meets first (the first start, chat, settings) into Bengali, Filipino, Hindi,
  Ilocano, Indonesian and Portuguese; a line a language does not have yet shows in English. What a server answers ("You are muted") is still written in its own code. Every
  control explains itself in plain words, and jargon is linked to the dictionary.
- **Open licences.** Code under the GNU AGPL 3.0 or later, the Library and documents under CC BY-SA
  4.0, the game data and the Accord in the public domain (CC0 1.0). More:
  [LICENSING.md](https://github.com/Shaostoul/Humanity/blob/main/LICENSING.md).
- **Standing rules.** Everything an operator or a person can do is reachable inside the app, not
  only from a command line; open source only; AI always optional; compute and bandwidth are a hard
  budget; each feature is planned whole and built in rungs. More: every system's design document,
  through [design/README.md](https://github.com/Shaostoul/Humanity/blob/main/docs/design/README.md).

## Where it stands

Before version 1.0, built in the open, and changing fast. Most of the real-life tools work today in
both the desktop app and the website; the network around them is young. The game has a working home
with power, water, plumbing, farming, crafting and a body to look after, inside a placeholder world
the ship generator is replacing. Multiplayer is wired but has not yet been tested as a whole.

More: [STATUS.md](https://github.com/Shaostoul/Humanity/blob/main/docs/STATUS.md) (built and planned, area by area), [ROADMAP.md](/library#roadmap) (the public
direction), [PRIORITIES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/PRIORITIES.md) (what comes next) and [FEATURES.md](https://github.com/Shaostoul/Humanity/blob/main/docs/FEATURES.md) (every
feature with its files).

## Where to go next

| You want to | Go to |
|---|---|
| Try it | https://united-humanity.us, or download the app at https://united-humanity.us/download |
| See what it means for you | [How HumanityOS Helps](/library#how-humanityos-helps) |
| Start using it | [Getting Started](/library#getting-started) |
| Run a server | [SELF-HOSTING.md](/library#self-hosting) |
| Change the game with a text editor | [Modding Basics](/library#modding-basics) |
| Write code | [Start Here](/library#00-start-here) and [CONTRIBUTING.md](https://github.com/Shaostoul/Humanity/blob/main/CONTRIBUTING.md) |
| Understand one system | [The design index](https://github.com/Shaostoul/Humanity/blob/main/docs/design/README.md) |
| Talk, ask or report a bug | https://united-humanity.us/chat or https://united-humanity.us/bugs |
