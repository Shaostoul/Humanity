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
a page of its own: Life your Profile, System Settings and Game the worlds you can play in. Chat, bottom
right, opens the chat. A corner's other pages are icons in a column along the side of the window, and pages
that belong together share one icon, with tabs in the top bar, after Back and Forward, to go between them (Planner, then Notes; Profile, then
Wallet). Help and How buttons show are under **More**, the icon above the question mark in the column under System, top right.

Rest the pointer on any button or box and a short hint says what it does. On the website, reaching
it with the Tab key shows the hint too, and a click or a tap closes it. A word underlined in colour
shows what it means.

Three things to know:

- **The app's pages are your real life. The game is a place you go into from the Game page.** Pressing
  **Game** opens the worlds you can play in; only a button there named Start, Continue or Play (or, with the four
  corners, the same button beside Game) takes you into the 3D world, and the 3D world is in the desktop app only.
- **Desktop only** below means the page needs the desktop app, usually because it uses the game or
  this computer. On the website the Menu still lists it, dimmed, and opens the download page.
- **The pages under Dev are for the people who build HumanityOS.** The desktop app lists them while
  Settings > Basics > **Developer mode** is on, which it is until you turn it off. With it off, only Bugs stays.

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
| Earnings | What you earned, paid and sold, kept on your own device. | Desktop and website | `/earnings` |
| Market | Buy, sell or give away real things: look through what people have listed, and message the seller. | Desktop and website | `/market` |

### Chat

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Chat** (the category's own page) | Messages with people, groups and servers, and what people share and stream. | Desktop and website | `/chat` |
| Watch | Live streams on a server, to watch here. | Desktop and website | `/watch` |
| Studio | Stream live from this computer. | Desktop only |  |
| Orgs | Organisations you run or belong to: their members, roles, invitations and a record of every change. | Desktop and website | `/orgs` |

### Humanity

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Humanity** (the category's own page) | The overview: you, your character and the people here, and what HumanityOS is. | Desktop and website | `/humanity` |
| Mission | Why HumanityOS exists, how it protects you, and how the work is going. | Desktop and website | `/mission` |
| People | The people on this server, who looks after it, and the people who build HumanityOS. | Desktop and website | `/people` |
| Votes | What people propose, and where you vote on it. | Desktop and website | `/votes` |
| Laws | Shows the rules that apply where you live, from the whole Earth down to your town. | Desktop and website | `/laws` |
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

### Game

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Game** (the category's own page) | The worlds you can play in: the one you were in last, your own, and the servers. Nothing starts until you press a button. | Desktop and website | `/game` |
| Avatar | You in the game: your characters, what you wear and carry, your quests and skills. | Desktop and website | `/avatar` |
| Home | Your home in the game, all on one page: crops, animals, water, power, air, machines and your things. | Desktop and website | `/your-home` |
| Workshop | Make things: every recipe, your home's benches and printers, and the big machines the whole colony shares. | Desktop and website | `/workshop` |
| Colony | The colonies: the mothership, where your home stands, and Earth, with what things really cost there. | Desktop and website | `/colony` |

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
| **Cheats** (the category's own page) | Every cheat in one place: creatures, travel, flight and stock. They work in the Dev play mode with cheats switched on. | Desktop only |  |

### Settings

| Page | What it is for | Where | Website address |
|---|---|---|---|
| **Settings** (the category's own page) | Everything you can change about this app, and the settings of a server you are on. | Desktop and website | `/settings` |
| Server settings | The settings of a server you are on: a member's, a moderator's and an admin's. | Desktop and website | `/server-settings` |
| Theme | How the whole app looks: its colors, icons, sizes, the four corners and what moves. | Desktop and website | `/theme` |

### Outside the menu

Pages you reach another way than the two rows.

| Page | What it is for | Where | Website address |
|---|---|---|---|
| Title screen | The first screen HumanityOS opens on: the way into the game, and every page in one list. | Desktop only |  |
| Servers you run | The servers running on this computer: start them, stop them and look after them. | Desktop only |  |
| Menu | Opens the list of every page, with help for this page and how the buttons show. | Desktop and website | `/menu` |
| Front page | The website's first screen: what HumanityOS is, in a few words and pictures. | Website only | `/` |
| Download | Opens the Download page: the HumanityOS app for a computer or an Android phone, where the game and every tool work. | Website only |  |

<!-- END GENERATED PAGE LIST -->

## More help

- **Help on each page**: on a computer each page's guide stands beside it, at the right (**Fold** puts it
  away, the **Guide** tab at the page's edge brings it back). It is also in the Menu's Help chapter (with
  the four corners, under **More**, the icon above the question mark in the column under System), and that is where a phone has
  it. The words are in `data/help/topics.json`, one file both apps read.
- **New here?** [Getting started](/library#getting-started) answers who, what, when, where, why and how.
- **Your privacy on calls**: [privacy.md](https://github.com/Shaostoul/Humanity/blob/main/docs/user/privacy.md).
- **Something not working?** The Bugs page, under Dev (with the four corners, an icon of its own in the
  column under System), sends a report to the people building HumanityOS.
