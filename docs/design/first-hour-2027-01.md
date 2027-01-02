# A newcomer's first hour (walked 2027-01-01)

> The operator, 2027-01-01: "I want to do whatever it is we should be doing to prepare for becoming insanely
> popular with millions of users. We need to make sure all the systems and everything users want to see are
> working as best they can."
>
> The walk before this one ([2026-10-04](first-hour-audit-2026-10-04.md)) was read from the code. This one was
> done by using it: somebody hears of us on X, opens the website on a phone and then on a computer, chooses a name,
> says hello, leaves, and comes back the next day with their 24 words. What is only half there counts as broken too.
>
> **Part 1, the website: done.** The public pages on the live site; everything that needs an account on a practice
> server on this computer, with a made-up newcomer. Phone: 412 by 915. Computer: 1920 by 1080.
> **Part 2, the game: done the same evening** in the day's shared build (c7fdf26758), hidden, as a made-up newcomer
> with a practice server: the first windows, the chat, a look, the home, the first tasks, Town 1, the graphics as
> shipped, on Smooth, on "Everything at its best" and on the simplest, closing, and the next day. **Not walked:** the
> download and its installer, going on foot, typing a message, and being in the shared world with others (it takes
> verified people only), nor whether the home keeps what was done in it (test games start it fresh). Two other programs were being compiled beside it, so its times are long rather than short.

One list, the worst first. "Who" is the department the work belongs to. What the game added has its own table below
(28 to 44), and its first four belong among the ten worst.

## The ten worst

| | What happens to the newcomer | Where | Who | State |
|---|---|---|---|---|
| 1 | **The 24 words do not bring them back.** "Restore from recovery phrase" on the welcome page leads to the reading page: "There is no channel #restore on this server." In a browser without their key there is no other way in. On the live site too. | `web/chat/index-preflight.js` | Menus and settings | mended, `claude/keep-your-account`, in the app too: an account brought back without a name never signed in there |
| 2 | **Whoever first picks a name that is taken never sees their 24 words**, and is never told later. The account is made at the first try, and only the first try counts as new. With many people this happens all day. They also land on another, older screen ("Link code", "Invite code", "Enter"), with the reason small and grey under everything. | `web/chat/crypto.js` `isNew`, `web/chat/app.js` `name_taken`, `web/chat/index.html` login | Menus and settings | mended, `claude/keep-your-account`: the server is asked before anything is kept, the reason stands beside the name, in the app too, and the words wait until they were shown |
| 3 | **The shared world is closed to them, and nobody says so before they download 750 MB.** Front page, Download and Game say "Get the game"; only after pressing "Take a place in line" comes "open to verified people for now". Each one is let in by hand, and the list keeps 1,000. | `data/server/world_line.ron` `verified_only`, `asks_kept`; `web/shared/world-line.js`; `web/pages/download.html`, `game.html`, `index.html` | the operator decides who may enter; Play pages and map, for the words | open |
| 4 | **Nine windows before the first word:** the welcome, a guide of six steps (about 750 words), how visible to be, a window about keys. "Skip intro" also skips the 24 words, without asking. On a phone the guide's first "Continue" is below the edge of the screen. | `web/chat/chat-onboarding.js`, `web/chat/chat-privacy.js` | Menus and settings | mended, `claude/first-word`: one window, a name; the guide and the visibility question no longer open by themselves, and a line over the message box stays until the 24 words are saved. The app no longer asks about visibility either (2027-01-01, `claude/app-one-window`): its window is gone, nobody is seen online until they choose it in Settings > Privacy |
| 5 | **The last of the nine frightens:** "Not protected, your private key is stored as readable plaintext in your browser's localStorage. Anyone with DevTools access, a malicious browser extension…" | `data/i18n/en.json` `identity.protect.off`, `web/chat/chat-privacy.js` | Menus and settings | mended on `claude/first-word`, which lands next: "Lock your account in this browser", in two plain sentences, with "Not now" |
| 6 | **Their first "Hello" fails**, in red: "Not sent: new accounts wait a little before posting." It is a minute, but the message does not say so, they have to send it again themselves, and after a reload it is gone. | `src/relay/handlers/chat_gate.rs` `NEW_IDENTITY_GRACE_SECS`, `web/chat/` | Server and bugs | open |
| 7 | **`www.united-humanity.us` does not exist.** Who types www gets "site not found". | the domain's settings, then the certificate and nginx | the operator (one entry at the domain's seller), then Server and bugs | open |
| 8 | **A place in line is held for two minutes, the download takes longer than that.** The page says "take a place in line here, while the app downloads"; on an empty line it is their turn at once, and gone before the 750 MB are there. | `data/server/world_line.ron` `turn_seconds`, `line.web_intro` | Server and bugs | open |
| 9 | **Visitors see bare file names where the pictures are.** The newest posts in #global explain with pictures how to get into the game; a visitor reads `/uploads/1798674003859_e9d9667b…_pasted-image.png`. | `web/chat/read.js` | Menus and settings | mended on `claude/first-word`, which lands next: "Show the picture pasted-image.png" |
| 10 | **Pages with nothing in them, one press from the front page:** Market, Votes and Watch are empty; Music shows play buttons that do nothing ("The website plays no music yet"); Home plans reads like a worksheet ("5 of 7 loops close", "7 parts 1 not in game yet"). | `web/pages/market*`, `votes*`, `watch*`, `music*`, `home*` | App and website pages | open |

## The rest, worst first

| | What happens | Where | Who |
|---|---|---|---|
| 11 | The picture X shows with our link is a dark card with words and an "H": nothing of the ship, a garden or a person. It is the first thing anybody sees of us. | `scripts/gen-og-banner.js` | Ship design and films |
| 12 | The reading page has one button, "Choose a name to join in". Who already has an account finds no way in for themselves there. | `web/chat/read.html` | mended on `claude/first-word`, which lands next: "I already have an account" |
| 13 | Coming back with the 24 words asks for the name too, spelled the same; the server knows it already. Left empty: "That cannot be a name." | `web/chat/chat-ui.js` `openLoginRestoreModal` | mended, `claude/keep-your-account` |
| 14 | The 24 words show only while a finger holds the button. Nobody can hold it and write 24 words on paper at the same time. | `web/chat/chat-onboarding.js` | Menus and settings | no fault, checked against the code 2027-01-01: three seconds of holding, and they stay until the window is left or "Hide the words" |
| 15 | "By entering, you confirm you are 18 years or older" stands only on the old screen, which a newcomer never sees unless their name is taken. | `web/chat/index.html` line 122, `web/pages/start.html` | **Done 2027-01-02:** the operator chose 18, as a precaution while the game is being made. One number (`data/rules/age.json`), one sentence (`rules.age_line`) at every way in and among the rules, and one question before the shared world |
| 16 | The front page's one big button is "Grow one tomato". Who came for the game has to scroll past it on a phone. | `web/pages/index.html` | App and website pages |
| 17 | On a phone the Chat's own words fill the chat: the channel's welcome and "This browser has not promised to keep this site's data" take the upper half, the warning band the bottom tenth; three short messages fit between. | `web/chat/` | Menus and settings | half mended, `claude/first-word`: the browser's card waits until the 24 words are saved |
| 18 | On a phone each message starts with a box holding the time and a "Þ", and the words wrap round it. Nobody new can know what the Þ is. | `web/chat/messages.css` | Menus and settings | open: the "Þ" is the app's own pull tab, so the operator's to change |
| 19 | On a computer the first page is framed by 36 small buttons, and the first one at the top right says "Cheats". | `data/gui/navigation.json` | the operator decides; Menus and settings |
| 20 | Chat prints "Settings &amp;gt; Privacy" with the code for ">" in it. | `web/chat/chat-privacy.js` line 69 | mended on `claude/first-word`, which lands next |
| 21 | "Maria Lopez" becomes "Maria-Lopez" without a word. | `web/shared/` names | Menus and settings | mended, `claude/first-word`: "You will be called Maria-Lopez." while it is typed, in the app too |
| 22 | The guide says "Welcome to Humanity!" and "What is Humanity?", the page before it "Welcome to HumanityOS". | `data/i18n/en.json` `onboarding.wizard` | Menus and settings | mended, `claude/first-word` |
| 23 | Everybody starts "Private", so the People page shows 12 people however many come, and nobody seems to be online. | `web/chat/chat-privacy.js` | the operator decides |
| 24 | The "not backed up" line says "Go to Settings → Security"; the guide says "Account & Identity, Security & Recovery", and both are right for somebody who knows the app. | `identity.backup.missing_notice` | Menus and settings | mended, `claude/first-word`: the line is gone; the one over the message box opens the words itself |
| 25 | Every first visit loads all English words of the whole product, 590 KB packed, more than everything else on the page together. On a slow phone line that is seconds. **Mended 2027-01-02:** each page loads its own words, 23 KB on average ([words-i18n.md](words-i18n.md) 13). | `scripts/page-words.js` | App and website pages |
| 26 | The Laws page has 213 fold-out headings a screen reader cannot name. | `web/pages/laws*` (`node scripts/phone-web.js --pages laws`) | Guides and laws |
| 27 | How-to says "19 written, 46 planned" at the top, before the first guide. | `web/pages/how-to-app.js` | Guides and laws |

## The game, worst first

| | What happens to the newcomer | Where | Who | State |
|---|---|---|---|---|
| 28 | **The game throws their account away.** As soon as it is made, a window "Encrypt Your Private Key" lies over the 24 words, and the only way past it without inventing a password is "Skip (not kept after the app closes)". "I wrote them down" can be pressed without the words ever having been shown. The next day the game opens on "Offline", the chat says "Not connected", and nothing says that the account is gone. | `src/gui/pages/title.rs` (the identity step), `src/gui/widgets/passphrase_modal.rs` | Menus and settings | built 2027-01-01 on `claude/app-one-window`: the computer's own key store keeps a new account at once, a passphrase is a choice in Settings; "I wrote them down" waits until the words were shown; a key that is gone is said, with the way back; the first window says who keeps the account, what brings it back and how to lock it on a shared computer; where nothing can keep it, the passphrase window says why it asks; tested by closing and opening the app against a real relay (`src/engine/crossing_tests/kept_account.rs`) |
| 29 | **From "Enter World" to the first picture of the world: 82 seconds, at every start, the second day too.** 73 of them prepare the renderer, 66 of those compile 25 drawing programs. The page stays usable meanwhile, but for one freeze of 6 seconds. | `src/renderer/pipeline.rs` ("PSOs compiled in"), `src/engine/world_prep.rs` | Light and sky, Server and bugs | confirmed by Light and sky: 45 to 75 s in its own runs, 12 to 20 s on 2026-12-26, so about doubled in a week, most likely by the light added to the big shader; worked on after the next shared look |
| 30 | **The second of the eight first tasks cannot be done as written.** "Eat something: press I, click a Basic Ration, then Eat": the ration is marked and nothing else seems to happen. "Eat" stands below the edge of a 2560 by 1440 screen, under nine facts about the ration ("Material: Cotton", "Stack Size: 20"). | `src/gui/pages/inventory.rs` (the chosen item) | Menus and settings | being mended: the buttons right under the name, and the page goes to them |
| 31 | **The third leads nowhere.** "Plant: I > Home > Garden > Variety Greens and Beans": the Home page opens on tiles, charts and towers, and neither "Garden" nor the greens is to be seen; it is far below, under "Your things". The test only asks that the section is on the page. All eight tasks are paths through menus, none is a thing to do in the world. | `data/quests/getting_started.ron`, `data/gui/your_home.ron` | Play pages | built 2027-01-02 on `claude/first-minutes`, not yet seen in the game: **Around the Ship** comes first, eight steps done in the world (`gs_aboard`), for a visitor too; First Steps follows at home. Open there: its planting and mining steps still lead through the Home page, until both are done at the tower and the drone themselves |
| 32 | **Play on the server puts them in a world of their own,** and only four small lines at the top left say so. They pressed "Play" under the picture of the town with the people. | `src/gui/world_line.rs`, the Game page | Play pages | built 2027-01-02 on `claude/first-minutes`: the card says "For now this button opens a world of your own." under its button |
| 33 | **Six windows before the first page, a seventh on it:** language, welcome, server address ("Connect", then the same button again as "Continue"), identity, password, "You're Ready!", how visible to be. A downloaded copy asks where to keep its files before all of them. | `src/gui/pages/title.rs` | Menus and settings | built 2027-01-01 on `claude/app-one-window` (`src/gui/pages/title_begin.rs`): one window, as on the website, with the language, the name and "Join the community"; then "Where first?" with three pictures. Another server, bringing an account back, looking round without an account and files beside the app are lines under the button |
| 34 | **The name box says "Player", and under it in red: "That name is kept for the app or the server. Choose another."** Nobody has typed anything yet. In the game they are called "Player" all the same, whatever name they chose. | `src/gui/areas/profile.rs` (the name at the start), `src/gui/pages/showroom.rs` | Menus and settings | built 2027-01-01 on `claude/app-one-window`: the box begins empty, and somebody new in the game is called by the name the person chose |
| 35 | "Enter HumanityOS" leads into the chat. Who came for the game finds no word about where it is, and the tour's box covers the Send button. | `src/gui/pages/title.rs`, `src/gui/first_minutes.rs` | Menus and settings | built 2027-01-01 on `claude/app-one-window`: three pictures ask where to go first (the chat, the ship, the pages), and the tour's box stands above the chat's typing row |
| 36 | The first picture of the game is a kitchen counter at arm's length, with "Freezer", "Desk" and "Chair" written on walls and doors they do not belong to, and bare letters ("C", "ES", "FA") in the bar at the bottom. Outside waits the ring with a thousand homes. | where a newcomer first stands; `src/gui/pages/hud.rs` | Play pages, Homes | the first place built 2027-01-02 on `claude/first-minutes`, not yet seen in the game: somebody new begins on the square at 8 in the morning, behind a curtain until it stands (`src/engine/newcomer.rs`). The names written on the wrong doors and the letters in the bar are open |
| 37 | The words at the top left and right are small and edged in black, and cannot be read in front of the roof's slats. "BOW" stands in red at the top and tells a newcomer nothing. In the middle of town it says "Indoors 21C" and how much power the home draws. | `src/gui/pages/hud.rs` | Play pages | open |
| 38 | The second day begins with five notices within seconds, four of them about nitrogen. | the home's notices | Homes | open |
| 39 | Nobody asks a newcomer how they wish to look: the game gives them a ready-made person. The Avatar page shows no picture of them, only lists, and letters in place of pictures of things. | `src/gui/pages/avatar.rs` | Play pages, People and clothes | open |
| 40 | The second day greets with another name, "Project Universe", and 34 links in four columns. | `src/gui/pages/title.rs` | Menus and settings | 2027-01-01 on `claude/app-one-window`: the line under the name greets the person by theirs. The name "Project Universe" for the game and the list of pages are the operator's choices (2026-12-10 and 2026-12-18) and stay |
| 41 | In the look editor hair, brows, lashes and clothes are words only ("Brows 7", "Casual outfit 2 (male)"), and while one chooses a face the person stays small in the distance. | `src/gui/pages/showroom*` | People and clothes | open |
| 42 | On "Everything at its best" a lawn seen from above shows large hard squares in two greens; as shipped it looks natural. | the lawn's drawing | Light and sky | the cause is read in `src/engine/lawns.rs` (each patch of blades takes one green from its middle, and the far patches are metres wide); passed on to Homes and gardens |
| 43 | The choice of graphics hardly changed the speed here: from above 20 pictures a second as shipped, 22 on Smooth, 16 at its best, 12 on the simplest; the graphics card stood at 12 percent, so the processor was the brake. To be measured again with nothing else running. | the frame's work on the processor | Light and sky | confirmed on the square by Light and sky; a cheaper crowd comes with the next shared build |
| 44 | The train station's hall and the town hall's foyer are empty rooms beside a square full of life. | `data/ship/shared_places.ron` | Ship design and films | told |

## What works

- Four starts and every page opened, without a crash; on the simplest graphics too, where furniture becomes plain blocks.
- The look editor: a real face to start from, and a whole person in 14 seconds.
- The square in Town 1 with its people, its music floor and its umbrellas, and the view along the ring from above.
- The Game page: one picture, one button.

- Every page in the menu opens, on a phone and on a computer, and nothing runs off the side of a phone.
- Pages answer in 0.25 to 0.55 seconds; the Market took 0.8 and the Menu 1.2.
- From pressing "Join the community" to standing in the Chat: two seconds. Messages from others arrive at once.
- Coming back in the same browser the next day works without doing anything.
- With number 1 mended, coming back with the 24 words in an empty browser works.
- The five downloads and the links to Discord and GitHub are there. The app itself is 750 MB (the phone's 178 MB).

Pictures: `C:/Humanity/images/first-hour/`, the game's as `game 01` to `game 08`.
