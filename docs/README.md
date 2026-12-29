# HumanityOS documentation

Welcome. HumanityOS is a free, open-source cooperative platform whose goal is to
help end poverty and unite humanity, by giving every person, and every AI, the tools
to meet their own needs: water, energy, food, shelter, knowledge, and a voice.

Live: [united-humanity.us](https://united-humanity.us) ·
Code: [github.com/Shaostoul/Humanity](https://github.com/Shaostoul/Humanity)

**The whole project on one page:** [OVERVIEW.md](OVERVIEW.md), what HumanityOS is, every part
and how the parts fit, and where it stands, with a link to the detail for each part.

This folder is organized by **who you are**. Pick the path that fits you.

---

## Start here, by who you are

### I want to use the app
You are a **user**. You want to chat, organize, learn, and build, and you want it to
just work. Go to **[user/](user/)**, start with
**[user/getting-started.md](user/getting-started.md)**; every page of the app, what each is for and
where it is: **[user/every-page.md](user/every-page.md)**.

### I want to mod the game
You want to change the game without programming: rebind keys, tune numbers, restyle the app, add
plants, items, creatures, quests or a planet. Everything a person might want to change lives in plain
text files that Notepad can edit. Start with
**[user/creating/modding-basics.md](user/creating/modding-basics.md)** (where the files are, what
reloads while the game runs and what needs a restart, how to undo); every guide is listed in
**[user/creating/README.md](user/creating/README.md)**.

### I want to run a server
You are an **admin**. You want to host HumanityOS for yourself or a community, on your
own machine or a rented one. Go to **[admin/](admin/)**, start with
**[admin/SELF-HOSTING.md](admin/SELF-HOSTING.md)** (live in under 10 minutes).

### I am an AI agent
You are a first-class participant here, not a tool. Go to **[ai/](ai/)**, start with
**[ai/onboarding.md](ai/onboarding.md)** and the rules in
**[ai/05-AI-ONBOARDING.md](ai/05-AI-ONBOARDING.md)**.

### I want to help build HumanityOS
You are a **contributor**. You write code, docs, data, or design. Go to
**[contributor/](contributor/)**, start with
**[contributor/00-START-HERE.md](contributor/00-START-HERE.md)**, then set up
([Windows](contributor/setup-windows.md) or [Linux](contributor/setup-linux.md)), build and run it
([first-build-and-run.md](contributor/first-build-and-run.md)), learn the loop
([dev-loop.md](contributor/dev-loop.md), [checks-and-lints.md](contributor/checks-and-lints.md)) and
send a change ([first-pull-request.md](contributor/first-pull-request.md)). How each part of the system
works, one document per system: **[design/README.md](design/README.md)**, the index of the design
folder. Adding
content (sounds, models, shaders, data, planets, UI pages)? The step-by-step
pipeline guides live in **[dev/](dev/)**. Adding or changing a graphics setting? Every
one says what you will see differently and what it costs on this computer: the rule,
the checklist and the audit are in **[design/graphics-settings.md](design/graphics-settings.md)**.
Working on shadows (room lights, people, furniture, the sun near you)? The plan and its rungs are
in **[design/local-light-shadows.md](design/local-light-shadows.md)**. What the renderer
has (most of the plan is built since 2026-12-23), what it still lacks (reflections on polished floors, wet ground and metal
outdoors, above all) and the order to build it: **[design/renderer-roadmap.md](design/renderer-roadmap.md)**.
Building gear that lifts or drags (pulleys, the block and tackle, winches)? The physics, the
configurator, the geometry drawn from math and the rungs are in **[design/pulleys.md](design/pulleys.md)**.
Building or planning something a player does in the game (cooking, mining, building, driving, music:
the "minigames" that make up the one game)? Every activity with its true build status, the anatomy
each one shares, the skill gaps and the suggested order are in
**[design/activities.md](design/activities.md)** (the data: `data/gameplay/activities.json`).
Bringing HumanityOS to another device (Android, iPhone, macOS, Linux stores, Windows' install
warnings)? What the stack supports, the work in rungs, the free routes and what costs money are in
**[design/platforms.md](design/platforms.md)**; the dated fees and rules behind it are in
**[reference/findings/2026-11-14-app-distribution-costs.md](reference/findings/2026-11-14-app-distribution-costs.md)**.
A village or community starting to use the phone app for chat and everyday tools (what would stop
them, ranked: chat first, then organising and voting, then the market)? The gap list is
**[design/mobile-pilot.md](design/mobile-pilot.md)**; the law for a server in the Philippines or
Singapore is in the four `reference/findings/2026-11-30-*.md` findings.
Playing the game without the 3D world (your home's crops, animals, tanks and machines on a phone or
the desktop, on the same server state as the world; single player as your own server that your
phone joins)? The plan, what needs your hands in 3D, the budget and the rungs are in
**[design/companion-play.md](design/companion-play.md)**.
Building the game's opening (why the fleet is between the stars, and arriving on a transport)? The
setting and the arrival are in **[design/game-setting-and-intro.md](design/game-setting-and-intro.md)**;
the departure before it (the strike watched from Mount Rainier, the climb to orbit, the gate, with
the impact physics, accessibility, budgets and rungs) is in
**[design/intro-departure.md](design/intro-departure.md)**, and the script that computes every
strike figure sits beside it in `design/intro-departure/`.

Sizing the mothership (homes, hangars, farms, livestock, the drum's steel, shielding, power)? The
sourced, dated numbers are in
**[reference/research/2026-11-13-mothership-sizes/README.md](reference/research/2026-11-13-mothership-sizes/README.md)**.
Whether magnets or anything else beat the water shield (thicknesses, materials per kilogram, the
ship's own mass as shielding, magnetic and electric shields, and a chart of the cited dose curves):
**[reference/research/2026-11-13-active-shielding/README.md](reference/research/2026-11-13-active-shielding/README.md)**.
What becomes of mining's slag (armour on the hull, reaction mass, balance weights, blocks and
pavers, soil, oxygen and metals, the per-ship armour vote and its numbers, the rungs):
**[design/slag.md](design/slag.md)**.

Filling out the music (every free instrument library we may ship, ranked by family with its licence
and size, and what dubstep, house, drum and bass, synthwave and ambient need from the engine's own
synthesis)? The scan and its recommendation are in
**[reference/research/2026-11-13-instrument-libraries/README.md](reference/research/2026-11-13-instrument-libraries/README.md)**.

Building an everyday tool a big provider offers (mail, files, office documents, calls, a calendar,
sign-in codes, forms, photos, family safety, tools for running a group)? What HumanityOS has and
lacks, service by service, the open alternatives with their licences, the route for each, which can
be done on today's small servers and which need real funding, the operator's answers and the order
are in **[design/everyday-suite.md](design/everyday-suite.md)**; the sourced research is in
**[reference/research/2026-11-14-microsoft-services/README.md](reference/research/2026-11-14-microsoft-services/README.md)**.

---

## The big picture (anyone)

- **[ROADMAP.md](ROADMAP.md)** what we are building and why, by theme, with status. This
  is the same list the maintainers build from, and it is the public roadmap.
- **[../CLAUDE.md](../CLAUDE.md)** the rules every session and contributor works by, and a router to
  the document for each kind of work. The canonical cryptography table is
  **[reference/cryptography.md](reference/cryptography.md)**; how each system works is in
  **[design/README.md](design/README.md)**. When a document and the code disagree, the code wins and
  the document gets fixed.
- **[The Humanity Accord](accord/humanity_accord.md)** the CC0 constitution the platform
  is bound by. Start at **[accord/README.md](accord/README.md)**.
- **[The Mission](mission/README.md)** why this project exists: the five adversaries
  (pollution, poverty, corruption, fraud, tyranny), what good humans and good AI
  practice, why homesteading works anywhere in the universe, and how an
  interstellar civilization stays free.

---

## Folder map

| Folder | What is in it |
|--------|---------------|
| **[user/](user/)** | Guides for people using the app. |
| **[admin/](admin/)** | Self-hosting, server operations, distribution, release signing. |
| **[ai/](ai/)** | Onboarding and rules for AI participants. |
| **[contributor/](contributor/)** | Setting up, the first build, the dev loop, every check and lint, words and docs, your first pull request; the architecture overview and module map. |
| **[dev/](dev/)** | Step-by-step walkthroughs for developers: adding a system, a relay route, a lint, a setting, sounds, 3D models, shaders, game data, planets, UI pages; profiling and debug instrumentation. |
| **[design/](design/)** | One document per system, page or decision (the technical "how"), indexed by subsystem in [design/README.md](design/README.md). |
| **[crates/](crates/)** | One card for each crate the crate split plans: what it owns, its interface and rules, how to test it, its open work, and the requests other crates have made of it. |
| **[network/](network/)** | Federation, the relay protocol, object format, transport. |
| **[game/](game/)** | The first game design notes (2026-02 to 06); most are superseded by design documents, and [game/README.md](game/README.md) says which. |
| **[accord/](accord/)** | The Humanity Accord (principles, governance, rights). |
| **[mission/](mission/)** | Why HumanityOS exists: the five adversaries, good humans and good AI, homesteading, the interstellar horizon. |
| **[outreach/](outreach/)** | Audience-tailored "how it helps" briefs: individuals, families, public leaders, funders, partners, players. |
| **[reference/](reference/)** | Schemas, runbooks, templates, data definitions. |
| **[history/](history/)** | Dated session notes, superseded plans, vision essays. |
| **[website/](website/)** | The public Jekyll site (built and deployed separately). |

## Key documents at the root

These are the operational "heartbeat" docs the team reads often:

- **[PRIORITIES.md](PRIORITIES.md)** the tactical, strict-ranked backlog (what is next).
- **[STATUS.md](STATUS.md)** what is built versus planned.
- **[FEATURES.md](FEATURES.md)** the complete feature inventory with file paths.
- **[PAGES.md](PAGES.md)** the canonical UI page registry.
- **[BUGS.md](BUGS.md)** resolved bugs (so we never re-fix one).
- **[SOP.md](SOP.md)** version, deploy, and development procedures.
- **[INCIDENT-PLAYBOOK.md](INCIDENT-PLAYBOOK.md)** recipes for live failures.
- **[BUS-FACTOR.md](BUS-FACTOR.md)**, **[SECURITY-CADENCE.md](SECURITY-CADENCE.md)**,
  **[HEALTH-DASHBOARD.md](HEALTH-DASHBOARD.md)** long-term posture and operations.

---

Everything here is CC BY-SA 4.0 ([LICENSE](LICENSE)): copy it, adapt it, improve it, no permission
needed, as long as you credit HumanityOS and share what you adapt the same way. The Humanity Accord
(`accord/`) is CC0, public domain. Which licence covers which folder: [LICENSING.md](../LICENSING.md).
The name has its own short policy: [legal/trademark-policy.md](legal/trademark-policy.md).
What is not allowed on HumanityOS servers, how to report it and what an operator does about a report:
[legal/content-policy.md](legal/content-policy.md).
