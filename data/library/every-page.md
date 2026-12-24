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
a page of its own: Life your Profile, System Settings and Play Avatar. The bottom right one is Chat,
which opens the chat in a box over the page you are on. A corner's other pages are the icons in the column from it, and pages that belong together share one button, with a row across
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
| **Life** (the category's own page) | Your home, profile, tasks and maps. | Desktop and website | `/home` |
| Profile | Who you are, and what others see. | Desktop and website | `/profile` |
| Tasks | To do, in progress and done. | Desktop and website | `/tasks` |
| Maps | From the solar system to the ground. | Desktop and website | `/maps` |

### Stuff

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Stuff** (the category's own page) | What you own, and where it is. | Desktop and website | `/stuff` |
| Files | Shared files, and your own folders. | Desktop and website | `/files` |
| Wallet | Your balance, your address and sending. | Desktop and website | `/wallet` |
| Market | Buy, sell or give away real things. | Desktop and website | `/market` |

### Chat

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Chat** (the category's own page) | Messages with people, groups and servers. | Desktop and website | `/chat` |
| Watch | Live streams on this server. | Desktop and website | `/watch` |
| Studio | Stream live from this computer. | Desktop only |  |
| Organisations | Groups you run or belong to. | Desktop and website | `/orgs` |

### Humanity

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Humanity** (the category's own page) | What HumanityOS is, and its pages. | Desktop and website | `/humanity` |
| Mission | Why it exists, and how it protects you. | Desktop and website | `/mission` |
| People | Who is here, and who helps. | Desktop and website | `/people` |
| Governance | Proposals, and where you vote on them. | Desktop and website | `/governance` |
| Laws | The rules and laws where you live. | Desktop and website | `/laws` |
| Rules | This server's rules, reports and appeals. | Desktop and website | `/rules` |
| Donate | Ways to support HumanityOS. | Desktop and website | `/donate` |
| Roadmap | What is being built next. | Desktop and website | `/roadmap` |
| Devlog | Every update, newest first. | Desktop and website | `/devlog` |

### Apps

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Apps** (the category's own page) | Tools, games and other free programs. | Desktop and website | `/apps` |
| Notes | Your own notes, kept here. | Desktop and website | `/notes` |
| Calendar | Your month, with its events. | Desktop and website | `/calendar` |
| Calculator | With scientific functions and a history. | Desktop and website | `/calculator` |
| Music | Endless music to tune and save. | Desktop and website | `/music` |
| Websites | Read here, or opened in your browser. | Desktop and website | `/websites` |

### Library

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Library** (the category's own page) | Guides, the dictionary and the Humanity Accord. | Desktop and website | `/library` |
| How-to | Step-by-step how-tos to tick off. | Desktop and website | `/how-to` |

### Play

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Play** (the category's own page) | Your avatar, and the way into the world. | Desktop and website | `/avatar` |
| Your home | Crops, animals, machines and your things. | Desktop and website | `/your-home` |
| Colony | The mothership and Earth, with real prices. | Desktop and website | `/colony` |
| Market | Trade game items with other players. | Desktop and website | `/game-market` |

Planned, not built yet: Worlds, Servers.

### Dev

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Dev** (the category's own page) | The developer's tools, in one place. | Desktop and website | `/dev` |
| Bugs | Report a problem, or see known ones. | Desktop and website | `/bugs` |
| Testing | Features to try, passed or reported. | Desktop only |  |
| Performance | Graphics card, processor and memory use. | Desktop only |  |
| Planet Tuner | Change how a planet is made, live. | Desktop only |  |
| Claude | What the AI agents are doing. | Desktop and website | `/dev#claude` |
| Journal | What the game recorded, and your marks. | Desktop only |  |
| AI | The AI engine's state, and its tests. | Desktop only |  |
| Ops | How the servers are running. | Website only | `/ops` |
| Widget Playground | Every widget, to try and compare. | Website only | `/widgets` |

### Cheats

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Cheats** (the category's own page) | Creatures, travel, flight and stock. | Desktop only |  |

### Settings

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Settings** (the category's own page) | Everything you can change. | Desktop and website | `/settings` |
| Server settings | The settings of a server you are on. | Desktop and website | `/server-settings` |
| Theme | Colors, icons, sizes and motion. | Desktop and website | `/theme` |

### Outside the menu

Pages you reach another way than the two rows.

| Page | What it is for | Where | Website address |
|---|---|---|---|
| Title screen | The first screen: every page in one table of contents, and Play. | Desktop only |  |
| Servers you run | Servers running on this computer. | Desktop only |  |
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
