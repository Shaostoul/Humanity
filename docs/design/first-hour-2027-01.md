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
> **Part 2, the game: still to do** (download, start, their look, Town 1, other people, chat, their home, leaving,
> coming back; on high and on the simplest graphics).

One list, the worst first. "Who" is the department the work belongs to.

## The ten worst

| | What happens to the newcomer | Where | Who | State |
|---|---|---|---|---|
| 1 | **The 24 words do not bring them back.** "Restore from recovery phrase" on the welcome page leads to the reading page: "There is no channel #restore on this server." In a browser without their key there is no other way in. On the live site too. | `web/chat/index-preflight.js` | Menus and settings | mended, `claude/keep-your-account`, in the app too: an account brought back without a name never signed in there |
| 2 | **Whoever first picks a name that is taken never sees their 24 words**, and is never told later. The account is made at the first try, and only the first try counts as new. With many people this happens all day. They also land on another, older screen ("Link code", "Invite code", "Enter"), with the reason small and grey under everything. | `web/chat/crypto.js` `isNew`, `web/chat/app.js` `name_taken`, `web/chat/index.html` login | Menus and settings | mended, `claude/keep-your-account`: the server is asked before anything is kept, the reason stands beside the name, in the app too, and the words wait until they were shown |
| 3 | **The shared world is closed to them, and nobody says so before they download 750 MB.** Front page, Download and Game say "Get the game"; only after pressing "Take a place in line" comes "open to verified people for now". Each one is let in by hand, and the list keeps 1,000. | `data/server/world_line.ron` `verified_only`, `asks_kept`; `web/shared/world-line.js`; `web/pages/download.html`, `game.html`, `index.html` | the operator decides who may enter; Play pages and map, for the words | open |
| 4 | **Nine windows before the first word:** the welcome, a guide of six steps (about 750 words), how visible to be, a window about keys. "Skip intro" also skips the 24 words, without asking. On a phone the guide's first "Continue" is below the edge of the screen. | `web/chat/chat-onboarding.js`, `web/chat/chat-privacy.js` | Menus and settings | mended, `claude/first-word`: one window, a name; the guide and the visibility question no longer open by themselves, and a line over the message box stays until the 24 words are saved. The app still asks about visibility once: that window goes after claude/joint-seven, which reworked it, has landed |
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
| 15 | "By entering, you confirm you are 18 years or older" stands only on the old screen, which a newcomer never sees unless their name is taken. | `web/chat/index.html` line 122, `web/pages/start.html` | the operator decides; Menus and settings |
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

## What works

- Every page in the menu opens, on a phone and on a computer, and nothing runs off the side of a phone.
- Pages answer in 0.25 to 0.55 seconds; the Market took 0.8 and the Menu 1.2.
- From pressing "Join the community" to standing in the Chat: two seconds. Messages from others arrive at once.
- Coming back in the same browser the next day works without doing anything.
- With number 1 mended, coming back with the 24 words in an empty browser works.
- The five downloads and the links to Discord and GitHub are there. The app itself is 750 MB (the phone's 178 MB).

Pictures: `C:/Humanity/images/first-hour/`.
