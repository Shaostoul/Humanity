# The website's front door: a title screen with tools in it

**At /start since 2026-12-28** (`web/pages/start.html`, `web/pages/start-app.js`). The front page itself is the introduction
that was /hi; section 13 says why and what leads where. Everything below is about the page at /start, which was the front
page when it was written.

**Status (2026-11-02, evening): BUILT, rungs 1 to 4 of section 10.** The operator adopted it the
same day ("Let's do it."; on the signed look "Keep and update devlog too."; on chat "Let's exclude
it from the front page. It's not worth the hassle."), and it is now the live front page
(`web/pages/index.html`), in the standard 1,100 px column, with the relay's `/api/front-door`, the
server checking a release's signatures itself (`POST /api/release-signature`), the Devlog on the
same cards, the Library reading `?q=`, and a `robots.txt`. What was built and how is section 12;
the prototype (`web/prototypes/front-door/` (removed)) was deleted once the page replaced it, its findings
kept in sections 2, 3 and 7. Earlier the same day it was revised after his three answers: **no
chat on the front page** (section 4), **a signed release's card dressed its own way** (section
3.1), and his real screen, **2560 x 1440 on a 65-inch TV** (section 3.2). What is still his is in
section 8. This answers decision 6 of [app-bottom-strip.md](app-bottom-strip.md) (section 7), the
journal's open LANDING PAGE question.

**Dressed as the app's title screen, 2026-12-22** (web-native-parity.md, rung 4; `src/gui/pages/title.rs`
`draw_hub`): the name in the title size and the accent, the mission under it in the body size where it stood
over it in bold capitals, the facts small, Start here 300 wide in the heading size as Enter World is, and
nothing bold. Its cards, buttons and text boxes are the shared widgets. What it holds and the order below the
title are unchanged. Held by `scripts/tests/front-door-look-web.test.js`.

**The choices themselves, not a button in front of them, 2026-12-22.** "What brought you here?" and its seven
choices show at once under the search, where the button "New here? Start here" was; the button, its words and its
code are gone. A visitor on X whose basil was dying said they would not get through an onboarding to find help, and
the operator, asked whether the choices should replace the button, answered: "Yeah, let's try that". The rule it
leaves: a useful choice never waits behind a button that only reveals it. Section 7.3 says how it looks and behaves.

## 0. The operator's words

2026-10-30, after neither a game-first nor a tools-first hero got people to care:

> I almost want to change the landing page to be something more utilitarian instead of just a
> landing page.

2026-11-02, on a "Start here" page built round one search box over the How-tos and the Library:

> I like this. We want to get people a bit interested but, provide tools/info that's useful
> immediately. A "if you're new, click here" might actually be the right call. How do you
> recommend making it better than the onboarding page?

2026-11-02, on what the front page should be:

> I'm still not sure. I feel like it needs to be informative but, also useful. Kinda like a title
> screen on a game with buttons to elsewhere about more indepth info about various aspects. Maybe
> we could do a like a live feed of the software updates. We #announcements, we could post little
> cards for each. Like a single row with like 1 to 9 card columns. I don't know how it'll look on
> my monitor or phone so I'm not sure how many is too many. We could have a read only bit of the
> #general chat so people can see activity beyond just updates. Kinda like the update cards in
> height, maybe only like 5 to 9 lines of text with standard page width aligned with other
> elements.

2026-11-02, his answers to the first version of this design:

> That's fair. We can just exclude the chat on front page.

> Can we also catch we I sign a version? Like normal updates are one color or something and then
> when I sign its widget dressing is slightly different from the normal update ones. Or something
> like that?

And his screen, relayed the same day: 2560 x 1440, a 65-inch TV used as his monitor (his
screenshots arrive downscaled to 2000 x 1125).

And the standing evidence (memory `feedback_homepage_comprehension_failure`, 2026-08-24): real
people handed his phone could not tell what the site is or "the reason why they're spending time
on this thing at all". The fix it names is placement, not deletion: say what it is and what you
would do first, keep the mission but stop leading with it, and test on cold readers rather than
re-judging taste.

## 1. What exists today (read and measured 2026-11-02)

- **The front page** (`web/pages/index.html`, "one breath per screen", 2026-07-16, the dawn clip
  added 2026-10-04): a hero ("Free tools for growing food, collecting water, and making power.",
  Download free, See what it looks like), the Silverdale dawn clip, the task-board picture, six
  feature cards and the game clip, "How the software fights back", "It costs nothing", the dream,
  a proof bar, "Come build it with us". Measured in the same browser as the prototype: **11,699 px
  tall at 2560 x 1440 (8.1 screens) and 9,528 px on a 390 x 844 phone (11.3 screens)**. Nothing on
  it is useful by itself: no search, no guide, no sign that anyone has done anything this week.
  Its words are not keyed (no `data-i18n`), and its styles carry colour literals.
- **The Onboarding page** (`web/pages/onboarding.html` (removed); folded into Tasks 2026-12-22, which shows
  its chains to a visitor with no account too): a hero ("Learn to provide for yourself"),
  four pillar paragraphs, eight tool tiles (Chat, Tasks, Maps, Market, Notes, Profile, Wallet,
  Settings), the quest chains from `data/onboarding/quests.json` with progress kept in the browser
  (`humanity_quest_progress`), and three buttons (Open the Chat, the Accord, back to the landing).
  Section 7.1 says where it loses a newcomer.
- **The tour** (`web/shared/onboarding-tour.js`): an opt-in card in the corner, the desktop's
  first-five-minutes steps (`data/onboarding/tour.json`): the recovery phrase, a first message, the
  world, where help lives. It orients a person in the app; it does not ask what they came for.
- **The chat's first-time wizard** (`web/chat/chat-onboarding.js`): five steps about the identity
  that was just made, before anything else. It said "Nobody reads your messages, they're
  encrypted.", untrue of channel posts; fixed the same day (BUG-223, section 4.1).
- **The How-to page's search** (`web/pages/how-to-app.js`, the rules in
  `web/shared/how-to-logic.js`) reads each how-to's title, summary, steps, its problems' signs and
  fixes ("people arrive with a symptom") and its tools. Six how-tos are written and 48 planned. It
  needs every word typed to appear, in the guides' own spelling, so plain words fail: **"my jar lid
  is bulging", "diarrhea", "throwing up", "power cut" and "my water is cloudy" each find nothing**
  (the ORS guide says "diarrhoea"; "my" and "is" are in no guide's words).
- **The Library** (`web/pages/library-app.js`): 268 documents in 25 shelves. Its full-text index
  `data/library/search-index.json` is now **9.5 MB** (its comment still says about 800 KB), fetched
  on the first key in its box. The front door must not fetch it.
- **#announcements:** one post per release since 2026-10-09: a rocket, the version in bold, a
  colon, the headline, a dot, and a "Release notes" link to the release on GitHub. The last 100
  were read from the live server: **all 100 by the Deploy Bot, all 100 in that format, covering
  2026-10-05 to 2026-10-25 (about five releases a day)**; the headline is 60 characters at the
  median, 82 at nine in ten, 103 at the longest. The post is made when the release is built, so it
  never says whether the release was later signed.
- **The desktop app:** the Humanity page is to become the overview (answer 5 of
  [app-bottom-strip.md](app-bottom-strip.md), section 7), after a plan for the top menu, Play,
  Characters and the Characters page.

## 2. The layout

One page column for everything, so every block lines up with every other ("standard page width
aligned with other elements"): the site's usual 1,100 px (Humanity, Civilization, Governance,
Laws, Market, Trade, Wallet and Watch all use it), with a 16 px gutter.

```
 +------------------------- top menu (shell.js) ---------------------------+
 |                  END POVERTY. UNITE HUMANITY.     the mission, one line |
 |                          HumanityOS                                     |
 |  One free app with two halves: everyday tools for real life (private    |
 |  chat, tasks, notes, a marketplace, votes, and a library of practical   |
 |  guides on food, water, power and first aid), and a 3D space game that  |
 |  teaches the same skills.                      what it IS, both halves  |
 |        No sign-up, no ads, nothing to buy. Open source, since 2019.     |
 |                                                                         |
 |   What do you need?                                                     |
 |   [ Try: cloudy water, a bulging jar lid, grow tomatoes          ]      |
 |                                                                         |
 |  What brought you here?                                     (section 7) |
 |  [Grow food]     [Safe water]    [Power at home] [Someone is sick...]   |
 |  [Play the game] [Meet people]   [Just looking]                         |
 |                                                                         |
 |  Or go straight to                                                      |
 |  [How-to guides] [The Library] [The game]      [Chat]                   |
 |  [Everyday tools][Why this exists][Decide together][What is being built]|
 |                                                                         |
 |  What changed lately                                     Every update > |
 |  [v0.1547.0 Signed] [v0.1546.0 ...] [v0.1545.0 ...] [v0.1544.0 ...]     |
 +----------------- unfinished-software warning (shell.js) ----------------+
```

- **The title screen** is the top: the mission as a small line over the name (the same words as
  the Humanity page, key `humanity.mission`), then one sentence saying what HumanityOS IS, with
  both halves in it (the tools AND the game: the memory names that duality as the thing people
  fail to assemble), then the plain facts. **The sentence changed on 2026-12-20** (GitHub issue
  76, BUG-575): the first one, "Free guides and tools for growing food, keeping water safe, making
  power and helping each other, and a space game that teaches the same skills.", named the game
  but left out the everyday tools `docs/OVERVIEW.md` names first (chat, tasks, notes, a
  marketplace, votes), so it read as survival guides plus a game; Grok's newcomer test
  (`docs/ai/grok.md`) caught it. The operator had adopted the design as a whole ("Let's do it."),
  not those exact words. The new sentence is Grok's, checked against OVERVIEW and the game's skills
  (first aid is a live game skill, `docs/design/activities.md`), and it keeps food, water and power,
  the words of the one card a cold reader praised (the share banner, `scripts/gen-og-banner.js`,
  unchanged). The title is "HumanityOS: free tools for real life, and a 3D space game" and the
  page's description a shorter form of the sentence whose game half ends by character 159, so a
  search result cut at about 160 still shows both halves. On his phone (412 x 915) it is five
  lines and the search stays on the first screen; on his screen the page is still
  one screen. The search's survival hints and the seven answers stay: the search reads only the
  guides and the Library, which its hints match, and the answers reach both halves (four guide
  answers, the game, Meet people for chat and trade, Just looking). **Under the facts, where each
  half runs** (2026-12-20, issue 75, Grok's own filing of the same newcomer test, which also said
  it could not tell the website from a desktop program): `front_door.runs`. Since 2026-12-22 it
  names the Android app too, because Grok read the line and told the operator that phones are web
  only: "Use the everyday tools here in your browser, or as an app on your Android phone. The 3D
  game is only in the desktop app for Windows, Mac and Linux, which has the tools too. It is all
  still being built." The first-visit welcome card's "A free platform"
  became "One free app" (`front_door.welcome_intro`), the lead's word. Then the search, then "What
  brought you here?" with its choices (since 2026-12-22; a button that opened them before), then the
  buttons. Like a game's title screen, everything a person can do is on the first screen; unlike
  the current page, the useful thing (the search) comes before any persuasion.
- **The eight buttons**, all to pages that exist, each with its line and its hint (words
  `front_door.dest_*`), as data (`destinations.json`, a button is a row). Since 2026-12-22 they stand under a
  heading of their own, "Or go straight to" (`front_door.menu_title`), with twice a section's room over it: once the
  seven choices showed at once, the two read as one wall of fifteen, and some pairs sound alike ("Play the game" and
  "The game", "Meet people" and "Chat"). The choices ask what someone came for; the buttons name the places.

  | Button | Opens | The desktop's page |
  |---|---|---|
  | How-to guides | `/how-to` | HowTo |
  | The Library | `/library` | Library |
  | The game | `/download` | Title (Play) |
  | Chat | `/start?welcome=1&return=/chat` (the existing first-visit step) | Chat |
  | Everyday tools | `/apps` | Apps |
  | Why this exists | `/humanity` | Humanity |
  | Decide together | `/votes` | Votes |
  | What is being built | `/roadmap` | none (the roadmap is web only) |

  Four across on a desktop and a laptop, two on a tablet and a phone. The Chat button stays: it
  opens the chat page; what the operator excluded is a slice of the chat shown on this page.
- **Under the title screen**, one section in the same column: the update cards (section 3). Download
  is one click away (The game), not a big button. No button on the page is the primary one until a
  choice is made: then it is the first thing to open.
- **What is gone** from the first screens: the clips, the picture, the six feature essays, the five
  adversaries, the proof bar. They belong on the pages the buttons open (the dawn clip on the game
  page or `/download`, "How the software fights back" in the Library beside the mission), which is
  the operator's call (decision 8.1).
- **Measured** (the prototype, 2026-11-02, its Start here button included): the whole page is
  **1,440 px tall at 2560 x 1440 (exactly one screen), 1,402 px on a 1366 x 768 laptop (1.8
  screens) and 2,246 px on the phone (2.7 screens)**, against 8.1 and 11.3 for the current page.
  On his screen at 100% scaling everything shows at once; on the laptop, the title, the search,
  Start here and the top of the buttons; on the phone, the title, the search and Start here, the
  buttons starting at the fold.

## 3. The update cards

**What a card holds:** the version, the date, the headline (up to five lines), and Release notes
(a link to the release on GitHub, only ever to `https://github.com/Shaostoul/Humanity/releases/tag/`:
the front door must not become a way to put any link before every visitor). About seven lines in
all.

**The narrowest readable card**, measured on the last 100 real headlines in the card's own font
(Noto Sans 0.98 rem, line height 1.45), lines each headline takes at each card width (`?measure=1`
on the prototype; the longest / nine in ten fit within / how many would be cut at four lines / at
five):

| Card width | Longest | 9 in 10 | Cut at 4 lines | Cut at 5 lines |
|---|---|---|---|---|
| 160 px | 7 | 6 | 42 | 19 |
| 180 px | 6 | 5 | 20 | 6 |
| 200 px | 6 | 5 | 10 | 2 |
| **220 px** | **5** | **4** | 1 | **0** |
| 240 px | 5 | 4 | 1 | 0 |
| 260 px | 4 | 3 | 0 | 0 |
| 300 px | 4 | 3 | 0 | 0 |
| 360 px | 3 | 2 | 0 | 0 |

So a card of **220 px with five headline lines** cuts none of the last 100; four lines would need
260 px and fewer cards. (Widths in CSS pixels: with display scaling, a CSS pixel is drawn on more
than one screen pixel, section 3.2.)

**How many fit**, with that rule, at each window (the 1,100 px column, and for comparison the
widest page the site has, Apps at 1,560 px), in CSS pixels. Measured in the prototype, except the
cells marked "by the rule", which follow from the column's width by the same sum:

| Window (CSS px) | Column 1,100 | Column 1,560 |
|---|---|---|
| **2560 x 1440 (his screen at 100%)** | **4** cards, 258 px each | **6**, 245 px |
| 2000 x 1125 | 4 | 6 |
| 1920 x 1080 | 4 | 6 (by the rule) |
| **1707 x 960 (his screen at 150%)** | 4 | 6 |
| 1366 x 768 (a common laptop) | **4**, 258 px | 5, 257 px |
| **1280 x 720 (his screen at 200%)** | 4 | 5, 240 px |
| 1024 x 768 | 4, 239 px | 4 (by the rule) |
| 768 x 1024 (a tablet upright) | 3, 237 px | 3 (by the rule) |
| 600 and 500 wide | 2 | 2 |
| 430, 390 and 360 wide (phones) | **a swipe row of 9**, 280 px (269 at 360), the next one peeking | the same |

Nine in a row needs at least 9 x 220 + 8 x 12 = 2,076 px of column. Neither column has it; only a
column the full width of a screen 2,108 px wide or more would (his screen at 100%: 9 cards of
270 px, by the rule), and that column would no longer line up with the rest of the site.

**The rule recommended:** as many cards as fit at 220 px or more, at most nine, at least two side
by side; below two, a swipe row of the newest nine. It follows the screen without a list of
breakpoints, it never shows a half card, and it is one number in a data file
(`config.json`: `card_min_px`, `card_max`, `card_gap_px`, `swipe_card_px`). In the standard
column it shows 4 on every desktop and laptop, his screen included at any scaling, 3 on a tablet,
a swipe row on a phone. If he wants the row to grow with a big screen, the whole page takes the
wide column (6 on his screen at 100% or 150%, 5 at 200% and on a laptop) and everything stays
aligned (decision 8.2). A fixed number was rejected: four is too many for a phone and too few for
nothing.

### 3.1 A signed release looks different

The operator asked for it (section 0). What "signed" means today, read from the code, not
guessed:

- **The mark of a signed release** is two files on its GitHub release, `release-manifest.json`
  (the version and every platform binary's SHA-256) and `release-manifest.json.sig.json` (an
  Ed25519 and a Dilithium3 signature over the manifest's exact bytes). `just sign-release vX.Y.Z`
  (the Justfile) builds the manifest with `scripts/make-release-manifest.js`, signs it with the
  passphrase-locked key, and uploads both (`docs/admin/release-signing.md`).
- **What the desktop app does with them** (`src/updater.rs` `evaluate_update`): it offers as an
  update only a release that is not a pre-release or a draft and carries `release-manifest.json`,
  and before installing it checks both signatures against the public keys compiled into it
  (`data/release/signing_pubkeys.json`, `src/release_update.rs` `verify_manifest_bytes`) and the
  download's SHA-256 against the manifest. So for a person, signed means: this version is one the
  desktop app will offer, and it checked that the project's keys made it.
- **Where the front door could learn it:**
  - The Deploy Bot's post: no. It is posted when the release is built, before anyone signs it.
  - GitHub's releases API from the visitor's browser: no. Every visitor's address would go to
    GitHub (the reason the fonts are self-hosted), and GitHub allows a browser 60 such requests an
    hour.
  - **The relay, checking the signatures itself (recommended).** `just sign-release` adds one
    step: it sends the same two files to the server (`POST /api/release-signature`). The relay
    keeps them only if both signatures verify against the same compiled-in public keys, records
    the version and the time, and `/api/front-door` gives that update `signed: true` (section 5).
    The route needs no secret, because only the project's keys can make a pair that passes, and a
    forged "signed" mark is impossible rather than merely unlikely. A one-time backfill sends the
    pairs already on GitHub. **It needs the signature check in the server build:**
    `release_update` is native-only today and placed in the GUI crate by the crate split ("native
    only, never called by the server", `docs/design/crate-split.md`), so its verify half (the
    public keys and `verify_manifest_bytes`) would move to a crate the relay links, a change to
    that plan (decision 8.4).
  - A weaker fallback: `just sign-release` tells the relay with the bot secret, and the relay
    trusts it. A stolen secret could then put the mark on a fake, though the desktop app would
    still refuse to install it.
- **The dressing** (the prototype, from theme tokens only): a signed card's top band takes the
  theme's verified colour (`--badge-verified`, the colour the chat gives a verified person)
  instead of the accent, the card gets a faint wash of the same colour, and a small "Signed" mark
  with a shield sits beside Release notes. The mark carries the word as well as the colour, the
  keyboard reaches it, and its hint (`front_door.signed_hint`) says what signed means for a
  person: "The project signed this version with its release keys. The desktop app offers only
  signed versions as updates, and checks the signature before it installs one." A card that is not
  signed stays exactly as it was. The mark's colour against its card, computed from the tokens:
  5.90 to 1 in the dark theme and 4.84 to 1 in the light (WCAG AA asks 4.5); the real build adds
  the pair to `scripts/tests/contrast.test.js`.
- **In the prototype**, the dressing shows on the real signed releases among the cards:
  **v0.1547.0 (signed 2026-10-28) and v0.1543.0 (signed 2026-10-23)**, read from the releases'
  files on GitHub on 2026-11-02 into `signed-releases.json`, which stands in for the endpoint's
  `signed` field. In the standard column v0.1547.0 is the first card; the wide column shows both.

### 3.2 On his screen: 2560 x 1440 on a 65-inch TV

- **The size of a pixel:** a 65-inch 16:9 panel is 1,439 x 809 mm, so at 2560 x 1440 one screen
  pixel is 0.56 mm.
- **The type, in CSS pixels** (measured in the prototype): the name 70.4, the "what it is" line
  20.5, the search box 17.3, a button's name 16, a card's headline 15.7, a button's line 13.8, the
  Release notes link 13.6, the Signed mark 12. At 100% scaling a card headline is 15.7 screen
  pixels, 8.8 mm on his screen.
- **The reference** (Microsoft, "Designing for Xbox and TV", archived UWP guidance, `ms.date`
  2020-09-24, read 2026-11-02,
  <https://learn.microsoft.com/en-us/previous-versions/windows/uwp/xbox-apps/designing-for-tv>): the couch is
  "approximately 10 feet away from the screen"; a TV app's interface is scaled "at a default of
  **200%** for XAML apps and **150%** for HTML apps" on a 1920 x 1080 picture; and the "rules of
  thumb" are "Main text and reading content: 15 epx minimum" and "Non-critical text and
  supplemental content: 12 epx minimum". For an HTML page that is main text at least 22.5 of 1,080
  rows (2.1% of the picture's height, 16.9 mm on his TV) and other text at least 18 rows (1.7%,
  13.5 mm).
- **So at 100% scaling, no:** a card headline is 1.1% of the picture's height, about half the
  10-foot minimum, and the button lines and the Signed mark are smaller still. At a desk distance
  it reads; from a sofa it does not.
- **At 200% scaling, yes:** Windows' display scale at 200% (or the browser's zoom at 200%, or the
  site's own font size in Settings, which sets the root size every `rem` on the page follows) makes
  the page a 1280 x 720 layout drawn at two screen pixels each: a card headline becomes 31.4 screen
  pixels (2.2%, 17.6 mm), above the HTML minimum, and the Signed mark 24 (1.7%), exactly at the
  minimum for other text. The page reflows to the laptop layout: 4 cards (5 in the wide column),
  the update row just under the first screen. At 150% (1707 x 960) the headline is 1.6%, still
  under it.
- **Recommendation:** do not make the page guess at a TV (a 2560-wide window is as likely a
  27-inch monitor at a desk); the scaling is the person's, and the 200% shots show the page holding
  up under it. For his own sofa use, Windows' 200% scale (Settings > System > Display) is the
  setting that meets the 10-foot guidance on every page, not only this one.

## 4. No chat on the front page (decided 2026-11-02)

The operator, after reading section 4.1: "That's fair. We can just exclude the chat on front page."
So the front door shows no channel's posts, and the prototype's read-only slice of #general is
gone (its 21 words are out of `en.json`). The Chat **button** stays, opening the chat page. The
findings below are kept because they still matter: they are the evidence behind BUG-223's open
question of whether channel reading becomes members-only.

### 4.1 Who can read #general today (found 2026-11-02)

- **Anyone on the internet, without signing in.** `GET /api/messages?channel=<any channel>`
  (then `src/relay/api.rs` `get_messages`, now in `src/relay/chat_access.rs` (checked 2026-12-16), routed in `src/relay/mod.rs` `build_router`) asks for no
  key and no signature; its only limit is the per-address Read allowance (240 at once, 1,200 a
  minute, `src/relay/ip_limit.rs`). For every post it returns the poster's **full public key**
  (`from`), their display name, the words, the time to the millisecond and the message id. Checked
  on the live server on 2026-11-02, reading counts only and not one person's words: #general
  answered **144 posts from 18 keys, 2026-05-21 to 2026-10-19, 22 of them in the last 30 days**.
- **The website shows it only to someone with a key.** `web/chat/index.html` sends a visitor with
  no key to `/?welcome=1`. But a key is free and made in a second, and the chat page itself loads
  each channel's history through the same open endpoint (`web/chat/app.js` `loadHistory`).
- **Every channel is the same.** No channel can be members only today: the same endpoint serves
  #local too (its promise is that it never leaves this server, a federation promise, not a privacy
  one). The Files page has a members-only switch (`media_visibility`); chat has none.
- **The wizard said the opposite**: "Nobody reads your messages, they're encrypted." True of direct
  messages (sealed), false for channel posts. Fixed the same day (BUG-223, 06ce44527): the line now
  says direct messages are sealed and channel posts are public.

### 4.2 Why a front-page slice would have widened who reads people's words

Today a post in #general is read by people who went into the chat, plus anyone who knows the API.
On the front door it would be put before every visitor, every screenshot and link preview, and
every search engine that runs a page's script; and the 144 earlier posts were all made by people
who were told nothing of it. Posting in a room you walked into is not consent to a billboard.

### 4.3 The safe design, kept for the record

If a chat slice is ever reopened, this was the safe default the operator weighed: off until an
admin marks a channel (at most one, set in Server Settings on both apps); only posts made after the
mark; everyone posting there told before they post, with a one-time OK the relay enforces; a
30-minute hold so a moderator can remove abuse first, an edit restarting it; no post from a key
joined less than 7 days ago (`registered_names.registered_at`); the display name only, plain text,
links not clickable, nothing else of the poster; "Take off the front page" for moderators; every
rule applied in the server. Better still, a channel made for the purpose rather than #general.

### 4.4 #announcements still needs a filter

The update cards are #announcements, posted by the Deploy Bot through the bot secret, one line per
release, no person's words: no consent machinery. The feed still takes only the bot's and the
server's own posts in that channel (a fresh server seeds #announcements read only,
`src/relay/mod.rs`, but admins and moderators can post in a read-only channel, and whether the live
channel is read only could not be checked), parses each into version, headline and link, keeps
only a link to the project's own release page, and drops anything else.

### 4.5 Still open, under BUG-223

Whether channel reading becomes members-only by default, an admin able to mark a channel public (a
chat setting like `media_visibility`, with history over signed requests on a members-only server),
and a `robots.txt` keeping search engines off `/api/` (the live site has none). The front door no
longer depends on either.

## 5. Where the data comes from

- **There today:** `GET /api/messages?channel=announcements&limit=9`, open to anyone, so the
  update cards can be built now; the prototype reads it.
- **Missing: one route, `GET /api/front-door`**, answering
  `{ updates: [{ version, title, url, at, signed }] }`: at most nine, the filter of section 4.4
  applied in the server, `signed` from the signatures the relay has checked (section 3.1). Feature
  `chat` in `src/relay/features.rs`'s route table (it reads the chat's #announcements); the
  existing Read allowance per address (no new limit needed: the page asks once per visit, and
  again only when a tab comes back after ten minutes, never by a timer). One indexed read per
  request (`idx_messages_channel` on `messages(channel_id, id)` exists) and one small lookup of
  signed versions, so **no cache**: CLAUDE.md's no-caches rule forbids one in our code before
  launch, and nginx's cache in front would be one we configure, so none there either.
- **And `POST /api/release-signature`** (section 3.1): a manifest and its signature file in,
  checked against the compiled-in public keys, kept only when both signatures verify. Storage: a
  small table of signed versions (version, the manifest's hash, when it was checked), created in
  the main schema batch as a new table (no ALTER, so BUG-046's order rule is not in play);
  `migration-guard` reviews it.
- **The search** reads, on the first key and never on load: the How-to index (12.9 KB), the
  planned list (10.1 KB), the Library's manifest (66 KB, titles and tags), the plain-words file
  (`data/front_door/search_words.json`, section 7.4) and the tables it names (since 2026-12-22 the plants'
  names, `data/plants.csv`, 72 KB), about 160 KB; never the Library's 9.5 MB full-text index.
  "Search the whole Library" hands the words to `/library?q=`, which the Library page has to learn
  to read (it opens on `#slug` only today).
- **No third party:** the front door asks nothing of GitHub or any other site, so no visitor's
  address leaves our servers (the self-hosted fonts' reasoning, `web/shared/theme.css`). The
  Devlog page asked GitHub's API from each visitor's browser (`web/pages/devlog-app.js`); since
  the build it reads this server's `/api/releases` instead (section 12).

## 6. What the desktop's Humanity page shares with it

The Humanity page is becoming the overview (answer 5); native first, so each pattern below is
built in egui and mirrored, not the other way round.

- **The destinations:** one file (`data/front_door/destinations.json`) whose rows carry both the
  website's address and the desktop's page (`native`), so the overview's buttons and the front
  door's are one list.
- **The update cards:** one widget, `src/gui/widgets/update_card.rs` and a matching CSS class, both
  on theme tokens, the signed dressing included (the verified band and the Signed mark with its
  hint by key); the same answer from `/api/front-door` of the server the app is connected to; the
  same count rule on the panel's width (`card_min_px`, `card_max`). The desktop already checks
  signatures itself in its updater, so its card can say Signed from its own check.
- **No chat slice on either** (section 4). Talking stays in the chat, and on the desktop in the
  chat footer (desktop only, answer 4).
- **The search:** the same plain-words file and the same matching, in the desktop's Library and
  How-to page and the website's, held to one fixture of queries and expected guides by both apps'
  tests, the way the how-to checkers share `tests/fixtures/how_to/broken.json` (built 2026-12-22,
  section 7.4).
- **"What brought you here?"** is the website's alone so far (checked against the code 2026-12-22: nothing
  in `src/` reads `goals.json`), so taking the button away changed nothing on the desktop. The goals file and its
  words (`front_door.goal_*`) are ready for it: on the desktop the question can be the first card of the first minutes (`src/gui/first_minutes.rs`), the quest
  chains already being the Tasks page's suggested cards.
- **Not on the front door:** the demo character's Overview (app-bottom-strip 5.5). The front door
  shows real activity instead (the updates); a pretend character there would need its own
  "Example" label on every tile and answers decision 7 of that design, which stays his.

## 7. What brought you here?, made better than the onboarding page

### 7.1 What the onboarding page does today, and where it loses a newcomer

- **It never asks what the person came for.** Everything is offered at equal weight: four
  pillars, eight tools, six chains.
- **It explains before it helps.** The first useful thing, the quest chains, starts **1,995 px
  down on a 2000 x 1125 screen (1.8 screens) and 3,251 px down on the phone (3.9 screens)**, under
  two sections of paragraphs.
- **Its tools lead with the app, not the need:** Chat, Profile, Wallet and Settings are half the
  tiles; the chat needs a key, and its first screen is the identity wizard.
- **It has no search,** so a person with a problem ("the jar lid is bulging") has no way in.
- **It does not remember the person,** beyond ticked steps.
- Its words are written into the page rather than keyed.

### 7.2 What was weighed

- **A. Ask what they came for** and answer within one click.
- **B. Search first:** one box that reads a symptom or a goal in plain words.
- **C. Reorder the onboarding page:** chains first. Cheaper, still no question and no search.
- **D. A tour:** exists (the corner card) and orients a person in the app, not in their need.

### 7.3 Recommended: A, with B beside it

"What brought you here?" with seven answers, each a row of data (`goals.json`): Grow food, Safe
water, Power at home, Someone is sick or hurt, Play the game, Meet people, Just looking. A pick
shows at once, on the same page:

- one sentence of answer, and **one** first thing to open (a How-to, a Library guide or a page),
  with no sign-up for any of them;
- where the same words bring a second kind of person, a second line under it for them (`also` in
  `goals.json`, 2026-12-22): Grow food answers someone starting out, and "Already have a plant that
  looks sick?" the one whose basil is dying. It opens a guide at the section that helps;
- **then, step by step:** the matching quest chain from `data/onboarding/quests.json` with "Step 1
  of 4", its meter and its next step, sharing the Onboarding page's progress
  (`humanity_quest_progress`), so a tick in either place is a tick in both;
- on "Someone is sick or hurt", before anything else: "If someone is in danger right now, call your
  local emergency number first.";
- remembered on this device (`hos_front_door_goal`): a return visit opens on "Welcome back. You
  picked Safe water." with the step reached, and "Pick something else".

**Shown at once since 2026-12-22** (the operator: "Yeah, let's try that"), right under the search:

- **On a wide screen** the choices stand in the menu's four columns, each with its line, in two rows.
- **On a phone** they are their names only, two across, 44 px each: 212 px in all at 375 x 812. In one
  column with their lines the seven took 446 px, in two columns with their lines 344, and people now scroll
  past them to the rest. The names say it by themselves, in Chinese too, and look unlike the menu's tiles under them.
- **One press shows the answer** under the choices. Where that is out of sight (a phone's first screen ends
  at the first choices), the page moves up to the question, so a press never looks like nothing happened.
- **"Welcome back"** and "Pick something else" are for a return visit. A fresh choice does not show them:
  the words were wrong for it, and the line pushed the choices down under the finger.
- **https://united-humanity.us/start#start** stops at the question, loaded fresh or typed with the page already open; the
  old address without `/start` still arrives.

The search sits above it on the same page (B). The Onboarding page then becomes the view of every
step (the cards' "See the whole chain"); its pillar paragraphs move to the Library or go.

**Better how:** the first useful thing (the search) is at 384 px on a 2000 x 1125 screen and
434 px on the phone, instead of 1,995 and 3,251; one question replaces four sections; nothing
needs a key.

### 7.4 The search reads plain words

`data/front_door/search_words.json` (the prototype's `search-words.json`) holds rows of words that mean the same ("diarrhea", "diarrhoea", "loose
stool"; "throw up", "vomit"; "power cut", "blackout") and a short list of small words to drop
("my", "is", "the"). A query becomes groups, each matched by any word in it; every group must
match. The How-to page's own search against the prototype's, on the same data:

| Typed | How-to page today | Front door |
|---|---|---|
| my jar lid is bulging | nothing | Test the seals on home-canned jars |
| diarrhea | nothing | Mix oral rehydration solution from a packet |
| throwing up | nothing | Mix oral rehydration solution from a packet |
| power cut | nothing | The first hour of a power cut (planned, said so) |
| my water is cloudy | nothing | Boil water to make it safe to drink |
| grow tomatoes | (no how-to) | Your First Tomato (Library) |

A row must hold only words that truly mean the same: "runs" sat in the diarrhoea row for one
screenshot and sent "diarrhea" to the furnace filter first ("so it runs as it should"). The list
is English; a translation brings its own (Spanish since 2026-12-25; Chinese since 2026-12-22,
`data/i18n/zh/front_door/search_words.json`, not a translation of this one but the words a Chinese reader
types). A phrase of a row is found anywhere in a Chinese question, since it has no spaces, the longest
first. Its rows were read by a second reader for the same rule: "frostbite" and "hypothermia" are two rows,
and so are "power cut" and "tripped breaker". `scripts/tests/front-door-web.test.js` 7b types each
example the search box itself gives, in every language with a list of its own, and each must find a guide.

**A sick plant, and every search (2026-12-22).** A visitor's basil was dying, and "basil dying", "my basil
is dying", "basil" and "plant dying" found no guide. Four things were missing:

- **A name stands for what it is.** `names` in `search_words.json` lists tables whose rows' names
  mean something else too: every plant in `data/plants.csv` (its English name, its name in the
  person's language, and their plurals) also finds what "my plant" finds. No list of plants is typed
  by hand, so a plant added to the table is found the same day.
- **A guide says what it answers.** `search` on a document in `data/library/catalog.json`: lines of
  what someone who needs it would type, in English, separated by `;`. A guide whose one line holds
  everything typed comes before one that holds it in pieces.
- **A word matches only where a word begins:** "seal" finds "seals", and "rice" no longer finds
  "price" nor "peas" "appears". Chinese and Japanese are matched anywhere, having no spaces.
- **One matching for every search:** `web/shared/plain-words.js` serves the front page, the
  website's Library and its How-to page, and `crates/humanity-core/src/plain_words.rs` the desktop's
  Library (`src/gui/pages/library/search.rs`) and How-to page (`src/how_to/view.rs`). Until then the
  desktop's Library looked for the whole question standing in a document word for word. In the
  Library the title counts most, then `search`, the headings, the tags and the text, and a result
  opens at the section that answers the most of what was typed.

**A person in danger (2026-12-22).** Every word typed must be answered, which is right for a jar lid and wrong for
"my husband wants to die": no guide says "husband". So `alone` in `search_words.json` holds rows of lines that say a
person is in danger (not breathing, bleeding badly, an overdose, wanting to die), one danger to a row. When a line fits what was
typed, the rest of the sentence is not looked for, and the first row that fits decides, so what cannot wait a minute stands
above the rest. It is only for danger to a person. It errs on the safe side: "I don't want to live in the city" also shows the guide on
mental health.

People write a danger in too many ways to list each. So a line may say several: `...` is any words or none, `took/taken` is
either, `someone` is any word of `people` in the same file, and apostrophes do not count. "someone ... collapsed" fits "my nan has
collapsed in the kitchen" and not "the greenhouse roof collapsed". Three readers (fresh Claude agents, not people) who had not seen the rows wrote 483 sentences of danger
and 350 everyday searches. With one phrase to a line the rows understood 41 of the second reader's 161; as they are now, 131 of the
third's 161 before those were looked at, and 1 of the third's 150 everyday searches set one off. The sentences are
`tests/fixtures/danger-search-cases.json`, held to in both apps. The next step up, a guess at the meaning when no line fits, is not
built.

The row `someone` in `same` lets
"my wife" or "my baby" find what a guide says of someone. A language's own list brings its own `alone`.

Chinese has one, of 14 kinds of danger. A Chinese phrase is found anywhere in a sentence, so its rows are longer: one that
also stands in everyday words is written with a word more, or with a space where the sentence ends (its `_alone` says
how). What is happening to a body now stands before wanting to die, so "he wants to die, he took a bottle of pills" opens
first aid. **Test such a list on sentences its writer has not seen:** the first Chinese rows caught 70 of a second reader's
182 sentences; after two rounds they caught 143 of 182 from a reader who had not seen them, and none of that reader's
100 harmless ones. What was still missed was added after, so the last list has no fresh count.

**Spanish (2026-12-25)** has a list of its own, `data/i18n/es/front_door/search_words.json`, with the words of many
countries side by side (alberca, piscina, pileta), and it brought three rules both twins follow:

- **Accents do not count**, in what is typed, in the lists and in the guides (`plain`): people leave them out, and "ñ" with
  them ("nino" finds "niño").
- **A danger is heard, not spelled.** `sounds` in a language's list says which letters sound alike ([as written, as heard]),
  so "corason", "balaso" and "inalador" are understood without a line for each. It counts for the `alone` lines only: an
  everyday word is looked for as it was typed.
- **A space after a row's word makes it the whole word:** "menta " (mint) is not in "mental", while the guides are English.

Two readers (fresh Claude agents, not people) who had not seen the rows wrote 339 sentences of danger in the Spanish of a phone,
without accents and with mistakes. The rows understood 143 of the first reader's 179 and, mended, 129 of the second's 160 before
those were looked at; 7 of the second's 90 everyday searches set one off. What was missed was added after. The sentences are
`tests/fixtures/danger-search-cases.es.json`, held to in both apps.

The examples live in `tests/fixtures/plain-search-cases.json`, one list for all five searches. When
someone's words find nothing, add them there first and see them fail. Another language's examples are
`plain-search-cases.<code>.json` beside it (Chinese and Spanish have them), tried with both ways of cutting. The one difference between
the twins: the browser cuts a Chinese question into words, and the desktop cuts out the small words
and looks for what stands between them (`text_find.rs` says why it carries no word cutter).

**Words about a person come first (2026-12-22).** "Died" and "sick" are said of plants and of people, so
"I want to die" once put a tomato guide on top (BUG-690). "Mental Health Under Strain" and "When Food or
Water Makes You Sick" now say what they answer, and the examples hold them first. Whoever adds a `search`
line or a row with such a word tries it as someone would say it of themselves.

**What is still missing:** no guide starts from what a person can see on the plant. "Pests and
Disease" has the method, but it is 15,000 words and starts from how to think about it; "Your First
Tomato" has a list by sign for one plant in a pot. A how-to, "What is wrong with my plant?", with its
sources, is the next piece; Grow food's second line and the search then lead to it.

## 8. Decisions for the operator

**Answered 2026-11-02:** no chat on the front page (section 4); a signed release's card dressed
its own way (section 3.1); then, the same evening, **adopt it** ("Let's do it.") and **keep the
signed look and put it on the Devlog too** ("Keep and update devlog too."). Under that "Keep" the
orchestrator took the standard 1,100 px column (decision 2) and the relay checking the
signatures itself (decision 4), as recommended. Built: section 12.

Still his:

1. **Where the old page's clips and "How the software fights back" go** (proposed: the game's page
   or `/download`, and the Library). The front door dropped them; they are in git history
   (`web/pages/index.html` before 2026-11-02) and their media files are still in `web/shared/landing/`.
2. ~~The column~~: the standard 1,100 px, built. The wide one is one value, `--fd-col` in
   `index.html`'s style, should he want six cards on his screen.
3. ~~The signed dressing~~: as shown, built, and on the Devlog.
4. ~~Where the server learns a release is signed~~: the relay checks the signatures itself, built
   (section 12).
5. **The seven answers** and the first thing each opens: his eye and a reviewer's on each
   answer before it goes live (teaching data needs a refutation pass, memory
   `project_teaching_data_needs_refutation`).
6. **The cold-reader test:** hand three people the phone with the front page's first screen and ask
   what it is and what they would do with it; their wrong guesses locate what is still unclear.
   Only a person can run it.

## 9. The prototype (deleted once the page replaced it)

`web/prototypes/front-door/` (removed) was the decision aid: a copy of this page with sample cards, a
measurement readout (`?measure=1`, the headline table of section 3) and the light theme for one
visit (`?theme=light`), kept off the live site. It was deleted on 2026-11-02 when the real page
took its place; its data files moved to `data/front_door/`, and what it measured is kept above
(sections 2, 3, 3.2 and 7). Its screenshots (`frontdoor-*.png` in that session's scratchpad: his
screen at 100% and 200%, a laptop, a phone, the search) were of the prototype; the real page's are
`frontdoor-live-*.png` (section 12). It is in git history for anyone who wants the readout back.

## 10. What the real build takes, in rungs

Rungs 1 to 4 are BUILT (2026-11-02, section 12); rung 5 is open.

1. **`GET /api/front-door`, updates:** the filter and parse of section 4.4, its route in
   `features.rs`, relay tests (`just verify-relay`), the relay check.
2. **The page:** `web/pages/index.html` becomes the front door (title screen, search, Start here,
   the update cards); its data in `data/front_door/` (`config.json`, `destinations.json`,
   `goals.json`, `search_words.json`); the words from this prototype; web tests for the card rule
   (widths in, counts out), the search (the fixture of 7.4) and Start here (the progress shared
   with the Onboarding page); `docs/PAGES.md`. The current page's clip and essays move (decision
   8.1).
3. **The signed mark:** after decision 8.4, the verify half of `release_update` where the relay
   can link it, `POST /api/release-signature` and its table, one step added to `just
   sign-release`, a one-time backfill of the pairs already on GitHub, `signed` in the endpoint,
   the dressing on the page, its contrast pair in `contrast.test.js`.
4. **The Library reads `?q=`.**
5. **The desktop's overview:** the update card widget (the signed dressing included) and the
   destinations, native first, with snapshots; the shared search fixture.

## 11. What could not be found out

- Whether the live #announcements channel is read only (no public route lists channel flags). The
  build no longer depends on it: the filter takes only the Deploy Bot's and the server's own posts.
- How people read the page: only the cold-reader test (8.6) can say.
- Whether search engines have indexed `/api/messages` already: there was no `robots.txt`. Section 12
  adds one and a `noindex` header; an address already in an index drops out when the engine next
  reads it.

## 12. As built (2026-11-02)

**The server** (`src/relay/front_door.rs`, its storage `src/relay/storage/front_door.rs`):
- `GET /api/front-door` answers `{ updates: [{ version, title, url, at, signed }] }`, the newest nine;
  `GET /api/releases?before=<cursor>&limit=<n>` the same cards a page at a time (at most 50) with
  `next`, for the Devlog. Both under the `chat` feature, in the Read allowance per address.
- The filter (section 4.4): a card only from the Deploy Bot's key (`bot_deploy_bot`) or the server's
  own; the post must read `**v<digits and dots>**: <headline>`, ending with at most one link, and
  only to that version's own release page; any other link, or a web address in the words, and the
  post is not shown. The card's URL is built from the version, never taken from the post; the
  headline is plain words, cut at 280 characters. All 2,354 posts of
  `data/announcements_archive.json` make cards (a test reads them).
- `POST /api/release-signature { manifest, signature }` (the two files' text) keeps the pair only
  when `humanity_protocol::release_signature::check_signed_release` passes: both signatures against
  the compiled-in release keys, a plain version, size limits. Table `release_signatures` (version,
  the manifest's SHA-256, both files, when checked), a new table, no ALTER. The Costly allowance
  per address (two signature checks a request). No secret: only the project's keys make a pair
  that passes.
- **The verify half moved** from `src/release_update.rs` (the GUI's) to
  `crates/humanity-protocol/src/release_signature.rs`, which the relay links; `release_update` keeps
  the signing commands and the launcher's sidecar check, `updater` the download. The layer plan,
  the crate cards and `docs/reference/cryptography.md` ("Release signing") say so. Its tests check
  the REAL signed pairs of v0.1547.0 and v0.1543.0 (`tests/fixtures/release/`) against the
  compiled-in keys.
- `just sign-release` sends the pair as its last step (`scripts/send-release-signature.js`);
  `just send-release-signatures vX.Y.Z` retries one, `--backfill` sends every release already
  signed on GitHub (to run once after the route deploys).
- Every `/api/` answer, `/uploads/` and a Files item's page carry `X-Robots-Tag: noindex`
  (`src/relay/mod.rs` `keep_out_of_search`).
- Found on the way, BUG-226: the server's own announcements were stored in #general, not their
  channel, so the feed could never have seen them.

**The page** (`web/pages/index.html`, `index-app.js`; the rules and the card `web/shared/front-door.js`,
`web/shared/update-card.css`; the data `data/front_door/`): as sections 2, 3, 3.1 and 7 describe,
in the standard column, with every word by key and every control hinted. The welcome step for
`/?welcome=1` moved in and follows only a `?return=` of this site (BUG-227: it followed any
address, `javascript:` included). The cards are asked for once a visit, and again only when the
tab comes back after ten minutes.

**The Devlog** (`web/pages/devlog.html`, `devlog-app.js`): the same cards a page at a time from
`/api/releases`, never GitHub's API (which sent every visitor's address to GitHub). What it gave
up: the release notes' full text in the page; each card's Release notes opens it on GitHub.

**The Library** reads `?q=` and runs that search on open. **robots.txt and /sitemap.xml**
(`web/robots.txt`, `scripts/gen-sitemap.js` from `data/site/public_pages.json`), put at the web
root by `scripts/sync-web-root.sh`; no nginx change.

**Measured in the built page** (headless Edge, exact viewports; a relay-only debug build of the
branch on loopback seeded with the last 100 real announcements, the two real signed pairs sent to
its route, which kept both): at 2560 x 1440 the whole page is one screen (1,440 px), four cards of
258 px, v0.1547.0 signed; at 412 x 915 (his phone) a swipe row of nine cards of 280 px, the next one
peeking, 2,100 px in all; no sideways scroll at either. Screenshots `frontdoor-live-*.png` in that
session's scratchpad: the page, the Devlog and the search at both sizes in both themes, Start
here with Safe water picked, and `/library?q=tomato`.

**Still open:** rung 5 (the desktop's overview: the update card widget, the destinations, the
shared search fixture done 2026-12-22); decision 8.1 (where the old page's clips go); the cold-reader
test (8.6); the seven answers reviewed (8.5). The How-to page reads the same plain words since
2026-12-22 (section 7.4).

## 9. The homepage, and what each site is for (operator, 2026-12-11; open)

Agreeing that one page should have one name on both apps, he went on:

> Agreed. I guess we need to rethink the homepage of the website then. How other people will use humanityOS. We've got all of these features we're providing through HumanityOS. So, anyone that makes a website won't have to worry about mentioning various things on their homepage. What do we make our homepage? This would be showcased as the difference between public.guide being more for the app and united-humanity.us being more about the global movement and general goal of facilitating a united-humanity.us.

The split it describes: **united-humanity.us** is the movement's front door (what HumanityOS is,
what a person can do with it today, the goal), and **public.guide** is a working server's front
door (the app itself: open it, restore from recovery phrase, chat, download). Every server that
runs HumanityOS gets a homepage, so the server's front door is the default every self-hoster
ships, and united-humanity.us is the one page written for the movement. Open: his confirmation of
that split, then a draft of each tested on cold readers before it ships (section 0's standing
evidence: a taste-only redesign already failed once).

## 13. The introduction is the front page (2026-12-28)

The operator, 2026-12-28: "I feel like the hi page should be the default homepage". Somebody who opens the site for the
first time does not know what it is; the introduction made that day for /hi tells them, and the title screen with its search
is for somebody who does. They are two jobs, so two pages:

| Address | What it shows |
|---|---|
| `/` | the introduction (`web/pages/index.html`), its words and pictures as they were at /hi |
| `/hi` | forwards to `/` (`web/pages/hi.html`): it is on printed cards, on X and in the groups |
| `/start` | the title screen with the search (`web/pages/start.html`) |
| `/#start`, `/?welcome=1` | sent on to the same part of `/start` (`toStartPage` in `web/shared/shell.js`) |

- **The way from one to the other** is one quiet line under "Grow one tomato": the search's own question, "What do you
  need?", with a magnifying glass. It is a line every language has already.
- **No server rule was needed**: nginx serves `start.html` for `/start`, and the forwards are pages. A server with its own
  front page (public.guide has the technical introduction) keeps it; there, /hi goes to that page.
- **The words come before the scripts.** Measured on an emulated phone at 1.6 Mbit/s with the processor slowed to a quarter:
  6.3 s to the first words with the scripts in front, as every other page has them, and 1.4 s with them behind. The word
  lists (560 KB) come last, brought by the menu. The menu's height is kept free, so nothing moves when it arrives. Somebody
  who chose the light theme or larger text sees the page in its standard look for that moment.
- **What anybody can do right away, and what not yet, stands over "Get the game"** (2027-01-01), in the words of the Download and the Game page:
  the shared world opens with a small group first, with the way to ask (flood-defense.md section 15). One small request after the page is
  drawn puts the sentence there that is true of this server: visitors may look round, it is closed for now, or none where everybody may come in.
- **The privacy page is linked in plain sight** at the end of the page (privacy-notice.md), and on /start as before.
