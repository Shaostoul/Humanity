# Every page of HumanityOS

A map of the app: every page, what it is for, and whether it is in the desktop app, on the website
or both. Use it to find where something lives, or to see what HumanityOS can do.

## Getting around

The top menu has ten categories. Pressing a category opens its own page, and in the desktop app a
second row underneath shows that category's other pages. Rest the pointer on another category's
button and the second row shows its pages instead, so you can look before you go.

The **Menu** button opens one list of every page. After the pages it has **Help**, the guidance for
the page you were on (the same words as the sections below this guide links to), and **How buttons
show**, where you choose pictures, names or both on the buttons and which top bar you use. With the
four corners (on a computer; the website starts with them) there is no Menu button. Each corner opens
a page of its own: Life your Profile, System Settings, Play Avatar and Society Humanity. Its other
pages are the buttons beside it, and pages that belong together share one button, with a row across
the top of the page to go between them (Planner, then Notes; Profile, then Wallet). Help and How
buttons show are under **More**, the last button beside System, top right.

Rest the pointer on any button or box and a short hint says what it does. On the website, reaching
it with the Tab key shows the hint too, and a click or a tap closes it. A word underlined in colour
shows what it means.

Two things to know:

- **The app's pages are your real life. The game is a place you go into through Play.** Pressing
  Play opens the game's own page; only its Enter the world button takes you into the 3D world, and
  the 3D world is in the desktop app only.
- **Desktop only** below means the page needs the desktop app, usually because it uses the game or
  this computer. On the website the Menu still lists it, dimmed, and opens the download page.

## The pages

The list below is written by a script from the menu's own data file and the words the app shows,
so it always matches the app. (Contributors: `node scripts/gen-every-page.js` after changing
`data/gui/navigation.json`; preflight and CI fail while it is out of date.)

<!-- BEGIN GENERATED PAGE LIST: node scripts/gen-every-page.js -->

### Life

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Life** (the category's own page) | Your own life: your home, your profile, your tasks and your maps. | Desktop and website | `/home` |
| Profile | You: your body and measurements, your identity, your interests and skills, and what others can see. | Desktop and website | `/profile` |
| Tasks | Your own tasks on a board: to do, in progress, done. | Desktop and website | `/tasks` |
| Maps | Every map in one place, from the solar system down to the ground. | Desktop and website | `/maps` |

### Stuff

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Stuff** (the category's own page) | Your stuff: what you own and where each thing is kept, your files, your money and the market. | Desktop and website | `/stuff` |
| Files | What people share on this server, the app's own folder, and your folders. | Desktop and website | `/files` |
| Wallet | Your wallet: its balance, its address and sending. | Desktop and website | `/wallet` |
| Market | Buy, sell or give away real things: look through what people have listed, and message the seller. | Desktop and website | `/market` |

### Chat

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Chat** (the category's own page) | Messages with people, groups and servers, and what people share and stream. | Desktop and website | `/chat` |
| Watch | Live streams on a server, to watch here. | Desktop and website | `/watch` |
| Studio | Stream live from this computer. | Desktop only |  |
| Organisations | Groups you run or belong to: members, roles, invitations and a record of every change. | Desktop and website | `/orgs` |

### Humanity

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Humanity** (the category's own page) | The overview: you, your character and the people here, and what HumanityOS is. | Desktop and website | `/humanity` |
| Mission | Why HumanityOS exists, how it protects you, and how the work is going. | Desktop and website | `/mission` |
| People | The people on this server, who looks after it, and the people who build HumanityOS. | Desktop and website | `/people` |
| Governance | Shows Governance: the proposals people put forward, and where you vote on them. | Desktop and website | `/governance` |
| Laws | Shows the rules that apply where you live, from HumanityOS down to your town. | Desktop and website | `/laws` |
| Rules | This server's rules, who moderates it, and how to report a problem or appeal a decision. | Desktop and website | `/rules` |
| Donate | Shows the ways to support HumanityOS: with money, or with something you made. | Desktop and website | `/donate` |
| Roadmap | What is being built next, and what changed lately. | Desktop and website | `/roadmap` |
| Devlog | Every update to HumanityOS, newest first, with what changed in each. | Desktop and website | `/devlog` |

### Apps

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Apps** (the category's own page) | Every program in one place: HumanityOS's own tools, the games on this computer and other free programs. | Desktop and website | `/apps` |
| Notes | Notes, written and kept here. | Desktop and website | `/notes` |
| Calendar | A month at a glance, with your events. | Desktop and website | `/calendar` |
| Calculator | A calculator, with scientific functions and a history. | Desktop and website | `/calculator` |
| Music | Explore the game's music: endless pieces in each genre, tune them, keep the ones you love and save them as audio files. | Desktop and website | `/music` |
| Websites | Websites, read here or opened in your browser. | Desktop and website | `/websites` |

### Library

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Library** (the category's own page) | Everything to read, and the step-by-step how-tos: the Humanity Accord, guides and the dictionary. | Desktop and website | `/library` |
| How-to | Step-by-step how-tos to follow and tick off, for real life and for this app. | Desktop and website | `/how-to` |

### Play

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Play** (the category's own page) | Play: the game. Opens Avatar, your character, with the world you go into and its Enter the world button. It never starts the game by itself. | Desktop and website | `/avatar` |
| Your home | Your home in the game, all of it on one page: crops, animals, water, power, air, the machines, what needs you in the world, and Your things: the storage, the garden, mining and your vehicles. | Desktop and website | `/your-home` |
| Colony | The colonies, chosen by the buttons at the top: the mothership, where your home stands (its address, its power and your home's tie to it, its captain, crew and hangars), and Earth (how big it is, its gravity and its day, and what steel, milk, cars and other things really cost there); for each, the way to the Map. | Desktop and website | `/colony` |
| Market | Trade game items with other players, and find or post sell orders for game items. | Desktop and website | `/game-market` |

Planned, not built yet: Worlds, Servers.

### Dev

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Dev** (the category's own page) | The developer's tools: bugs, testing, performance, and what Claude is doing. | Desktop and website | `/dev` |
| Bugs | Report a problem, and see the problems already reported. | Desktop and website | `/bugs` |
| Testing | The checklist of features to try by hand, each one marked passed or reported. | Desktop only |  |
| Performance | Where this computer's graphics card, processor and memory go while the app runs. | Desktop only |  |
| Planet Tuner | Change how a planet is made, live, and save it to its file. | Desktop only |  |
| Claude | What the AI agents building HumanityOS are doing, read from this computer's files. | Desktop and website | `/dev#claude` |
| Journal | The play journal: what the game recorded, and the moments you marked. | Desktop only |  |
| AI | The AI engine: its state, start and stop it against the fake engine, and pretend less memory to see every notice. | Desktop only |  |
| Ops | How the servers are running, and the operator's tools for them. | Website only | `/ops` |
| Widget Playground | Every widget the website uses, on one page, to try and compare. | Website only | `/widgets` |

### Cheats

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Cheats** (the category's own page) | Every cheat in one place: spawn creatures, travel anywhere, fly through walls and stock what you need. Only in the Dev play mode, with the cheats switch on. | Desktop only |  |

### Settings

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Settings** (the category's own page) | Everything you can change about this app, and the settings of a server you are on. | Desktop and website | `/settings` |
| Server settings | The settings of a server you are on: a member's, a moderator's and an admin's. | Desktop and website | `/server-settings` |

### Outside the menu

Pages you reach another way than the two rows.

| Page | What it is for | Where | Website address |
|---|---|---|---|
| Title screen | The first screen: every page in one table of contents, and Play. | Desktop only |  |
| Servers you run | The servers running on this computer: start them, stop them and look after them. | Desktop only |  |
| Menu | Opens the list of every page, with help for this page and how the buttons show. | Desktop and website | `/menu` |
| Download | Opens the Download page: the HumanityOS app for a computer or an Android phone, where the game and every tool work. | Website only |  |

<!-- END GENERATED PAGE LIST -->

## More help

- **Help on each page**: the Menu's Help chapter (with the four corners, under **More**, the last
  button beside System), or, on the website with the two rows, the help button. Each page's
  guidance is in `data/help/topics.json`, one file both apps read.
- **New here?** [Getting started](/library#getting-started) answers who, what, when, where, why and how.
- **Your privacy on calls**: [privacy.md](https://github.com/Shaostoul/Humanity/blob/main/docs/user/privacy.md).
- **Something not working?** The Bugs page, under Dev (with the four corners, a button of its own
  beside System), sends a report to the people building HumanityOS.
