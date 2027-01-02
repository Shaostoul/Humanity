# A walk through every page, January 2027

Asked for by the operator: "We really should do a Visual Quality / Quality of Life / Ease of Use audit/update on all pages. Just to
make sure everything is synced and beautiful. We like simple and clean but, not bland."

Every page of the app (44) and of the website (54 addresses) was drawn on 2027-01-01 and looked at with the eyes of somebody who sees
it for the first time. The measure is the rule of the friendlier pages: a picture before a sentence, one short line with the rest
behind a press, one screen without scrolling. Never hidden: safety, prices, legal notes and what is public.

**The marks, 1 (bad) to 5 (good).** *Looks.* *Comfort*: few steps, nothing typed twice, it remembers. *Ease*: does a newcomer know
within five seconds what the page is for and what to press? *Same*: is it the same page in the app and on the website? The marks are
one person's judgment from still pictures; nobody new to the app was asked.

**To draw them again:** the app with `just snapshot walk`, or on GitHub with
`gh workflow run pictures.yml --ref <branch> -f names="walk"` (`src/gui/page_walk_tests.rs`: each page as a new user has it and with
things in it, 1366 x 768); the website with `node scripts/walk-web.js <folder> --server https://united-humanity.us` (the same size and a
phone, with the words on the first screen and how many screens long the page is).

**What the pictures do not show.** The app's are drawn by a test that reaches no server and starts no game: "the server did not answer",
an empty Library, How-to, Apps or Websites, Your home before its world has loaded and the black middle of the title screen are the test's, and no mark counts them. Nothing was
pressed, so comfort is judged from the steps one can see.

## The ten worst, first

The lowest marks come first, and among near equals a wall of text and a page many people open. Left is the app, right the website.

| | Page | Looks | Comfort | Ease | Same | The worst thing | The smallest mend that helps most | Whose |
|---|---|---|---|---|---|---|---|---|
| 1 | Home plans | 2 | 3 | 2 | 1 | Two different pages under one name: the app begins with permits for friends and an old spiral house, the website with seven cards of cut-off figures. | The plan as a picture first, with a tank each for water, power, food and air; the figures behind a press; permits move to Your home. | open |
| 2 | Settings | 2 | 3 | 2 | 2 | The app opens on Account, with some 200 words about downloading and erasing your data; the website opens on Basics. | Open both on Basics; the erasing words appear when one presses Erase. | Menus and settings (being rebuilt) |
| 3 | Profile | 2 | 2 | 2 | 4 | "This is you!" opens on eighteen empty boxes: neck, thighs, blood type. | Open on name and picture, as others see them; measurements last. | mended |
| 4 | Avatar | 2 | 3 | 2 | 3 | The page about you has no picture of you: it begins with eight bars and a paragraph on skills. | You, standing, at the left; the bars beside you with icons; the skills' explanation behind a press. | Play pages |
| 5 | Music | 2 | 3 | 2 | 2 | 420 words round one Play button: tuning in Hz, semitones, off-beats. The website's buttons do nothing and 270 words say why. | Play, what is playing and the mood; everything else under "Sound settings", closed. On the website one line: the music plays in the app. | App and website pages |
| 6 | Notes (website) | 3 | 1 | 2 | 2 | "Unlock your key to see and change them", and no button to do it: the page is a dead end. | A button that leads to signing in and back to the notes. | mended |
| 7 | Laws | 2 | 3 | 2 | 5 | 460 words, a warning in small gray and sixteen filters before the first law. | "Where do you live?" first, large; the warning in one clear line that stays; the filters behind one button. | mended |
| 8 | Library | 2 | 3 | 2 | 5 | Four rows with twenty filters stand between a newcomer and the first book. | The filters behind one button; the shelves as pictures. | mended |
| 9 | Colony | 2 | 3 | 2 | 4 | Eight cards of sentences. Three always say that nobody and nothing is there yet, and until the world has loaded three more wait for it. | A picture of the ship; the cards that have something to say; one quiet line for what comes later. | Play pages |
| 10 | Orgs | 2 | 2 | 2 | 4 | Two small gray sentences on a dark field, and buttons called "Open a text" and "Your key, for someone who wants to invite you". | Two large choices with a picture each: "Start one" and "I was invited". | mended |

**1. Home plans**
![Home plans in the app and on the website](page-walk-2027-01/02-home-plans.jpg)

**2. Settings**
![Settings in the app and on the website](page-walk-2027-01/03-settings.jpg)

**3. Profile**
![Profile in the app and on the website](page-walk-2027-01/01-profile.jpg)

**4. Avatar**
![Avatar in the app and on the website](page-walk-2027-01/08-avatar.jpg)

**5. Music**
![Music in the app and on the website](page-walk-2027-01/06-music.jpg)

**6. Notes**
![Notes in the app, and the locked notes on the website](page-walk-2027-01/10-notes.jpg)

**7. Laws**
![Laws in the app and on the website](page-walk-2027-01/04-laws.jpg)

**8. Library**
![The Library in the app and on the website](page-walk-2027-01/05-library.jpg)

**9. Colony**
![Colony in the app and on the website](page-walk-2027-01/09-colony.jpg)

**10. Orgs**
![Orgs in the app and on the website](page-walk-2027-01/07-orgs.jpg)

**Mended already (2027-01-01):** the website's Avatar, Your home, Colony and Workshop say what they are once, in one line, instead of
three times; Your home there opens with a picture; Colony has no cards for what is not there yet, in both; the app's Your home
puts its tiles above "Show your home", and its opening paragraph is one line. Maps opens quiet: the date with one button that brings the
time's others, Sky events a switch like the other layers, the details beside the map only once something is chosen, and the controls said
once. Avatar's skills come before how they grow, which is behind one press. The Workshop's three notes over the benches are one line. A
server with nobody in its world says that it runs, and no count.

**Mended after that (2027-01-01, the open ones):**
- **Notes, Stuff and Organisations lead to signing in and back.** Their pages on the website said "Unlock your key" and had nothing to
  press. One shared piece (`web/shared/sign-in.js`) shows two large choices with a picture each, "I am new here" and "I have an
  account", or for a key that is only locked one Unlock button; Chat then has a bar that leads back to the page. The app's pages have
  the Unlock button itself (`src/gui/locked.rs`).
- **Organisations** opens on two large choices, "Start one" and "I was invited", and the second says in two steps how an invitation
  works. The gray buttons at the top come with the first organisation.
- **Profile opens on you**, as everybody sees you or as your friends do, and the card changes while you type. Public parts first,
  measurements last; who sees what is behind one press. Identity and Network Profile, two parts about the same person, are one: You.
- **The Library opens on its shelves as pictures**, over the page it always opened on: seven shelves to learn from, The Accord, The Game's
  Story, and the Dictionary, Things and what there is to learn. A picture is a shelf's own, by name, in `data/library/catalog.json`. The
  twenty filters are behind one button that names the one that is on.
- **Laws asks "Where do you live?" first**, large and with a picture until it is answered, then in one quiet line. The warning is one line
  that always stands there, its whole text one press under it. The thirteen filters are behind one button, beside the search.
- **The Workshop's benches are pictures**, and a phone opens on them: it opened on over a thousand recipes, 55 screens long.
- **The same galaxy behind both** (number 2 below): `ground` in `data/gui/theme.ron`, as strong as on the website.

## Five mends that help many pages at once

1. **Say it once.** Fourteen pages of the website begin with a line beside a light bulb, several of them with a gray line under it that
   says the same, then the title, then an introduction. On a phone that is the whole first screen (Profile, Settings, Tasks, Notes,
   Wallet, and the Play pages, which say "an example" three times). One line under the title, and the rest behind the Guide tab that is
   already there.
2. **The same sky behind both.** The website's pages lie on our own galaxy; the app's lie on plain black, which is most of why the app
   looks blander beside it. The app ships that picture already (`data/gui/backgrounds/galaxy.jpg`) and the Theme page can choose it: make
   it the ground a new user starts with. (Done 2027-01-01.)
3. **An empty page shows what it will be.** Stuff, Orgs, Votes, Watch, Market, Files and Notes are a title over a dark field when nothing
   is in them, which is how every newcomer meets them. One picture, one line, one button.
4. **Filters behind one button.** Library (20), Laws (16), Market (17 categories), Websites (11) and Apps (7) lay every filter out before
   the first thing one could want. Search first; "Filter" opens the rest. (The Library and Laws do since 2027-01-01.)
5. **Words for the person, not the programmer.** "No homestead blueprint loaded (expected data/blueprints/fibonacci_homestead.ron)",
   "Nothing loaded. Run scripts/build-library.js", "Steps to reproduce, expected vs actual behavior", "Link code", "Providers",
   "Celestial Bodies", "Verify features Claude shipped", "Tail logs".

## The ones to copy

![The Roadmap in the app and on the website](page-walk-2027-01/good-roadmap.jpg)

**Roadmap** (5 in everything): one picture one can press, one line about what is chosen, the rest behind "Read more", the same in both.
Near it: the website's **front page**, the **Game** page, **Calculator**, **Websites** and **How-to**.

## Every page

Left out of the ten although their marks are as low, because few people open them: Studio, Servers you run, Testing.

### Life

| Page | Looks | Comfort | Ease | Same | Worst thing | Smallest mend |
|---|---|---|---|---|---|---|
| Files | 2 | 3 | 2 | 4 | Three empty boxes, and to a visitor two notices that they are not signed in. | Gallery first; one notice with the button in it. |
| Market | 3 | 3 | 3 | 5 | Seventeen categories for an empty shop; "Directory", "Offerings", "Providers". | Categories only where something is listed; "Things" and "People who help". |
| Stuff | 2 | 4 | 4 | 5 | Nearly all of it is an empty dark field. | An empty shelf drawn, with the box to add the first thing on it. |
| Library, How-to | 3 | 4 | 3 | 5 | Library: above. How-to: an empty third column, and "46 planned" on the first line. | Open the first how-to there; leave out the planned ones. |
| Home plans | 2 | 3 | 2 | 1 | Above. | Above. |
| Maps | 4 | 3 | 2 | 3 | The app lays more than twenty buttons and seven lines of sky events over the sky. | One button for time and one for sky events; the empty right side goes until something is chosen. |
| Apps | 4 | 4 | 4 | 4 | Two rows of filters. | One button. |
| Calculator | 4 | 4 | 5 | 3 | The app lacks Converter and Currency, the website lacks Pulleys. | Bring each to the other. |
| Music | 2 | 3 | 2 | 2 | Above. | Above. |
| Websites | 4 | 4 | 4 | 4 | Cards of words. | Each site's picture, as drawn here before. |
| Tasks | 3 | 3 | 3 | 4 | Project, Search and Priority take three rows over an empty board. | One row. |
| Calendar | 3 | 3 | 3 | 3 | The app: a paragraph on mail kept for 30 days above the month, and the long form always open. | The form opens from "+ Event" as on the website; the large month of the website in the app. |
| Notes | 3 | 3 | 4 | 2 | The app's is good; the website's is above. | Above. |
| Profile | 2 | 2 | 2 | 4 | Above. | Above. |
| Wallet | 3 | 3 | 3 | 3 | Two introductions and a warning before the address; the app cannot send, the website can. | One introduction; what you have first. |

### Play

| Page | Looks | Comfort | Ease | Same | Worst thing | Smallest mend |
|---|---|---|---|---|---|---|
| Game | 5 | 4 | 5 | 4 | "0 people in its world" is the first thing said about a server. | Say a count only when there is one. |
| Colony | 2 | 3 | 2 | 4 | Above. | Above. |
| Workshop | 3 | 3 | 3 | 4 | Over a thousand recipes as words; on a phone 55 screens long. | The picture of what is made in front of each; on a phone a bench is chosen first (done 2027-01-01, each bench with its picture). |
| Your home | 3 | 3 | 3 | 2 | The app's good board of tiles stands under three blocks of small words; the website's page is a list of chips, seven screens long, with no picture. | The tiles come first; on the website a picture of the home and one line. (Judged from a picture of the running game of the same day: the test draws the page before the world has loaded.) |
| Avatar | 2 | 3 | 2 | 3 | Above. | Above. |

### Society

| Page | Looks | Comfort | Ease | Same | Worst thing | Smallest mend |
|---|---|---|---|---|---|---|
| Chat | 3 | 3 | 3 | 2 | Before it is connected the app shows "Not connected", a server's address and a dark room; the website a clear front door, with two boxes for codes nobody new has. | The website's front door in the app; the codes behind "I have a code". |
| Watch | 2 | 3 | 3 | 5 | "Nobody is streaming right now" over a dark field. | A drawn screen, and what was shown last. |
| Studio (app) | 2 | 2 | 2 | - | "Program", "Preview", "Cut to Program": for people who know a broadcast desk. | One button, Go live, with what people will see; the desk behind a press. |
| Orgs | 2 | 2 | 2 | 4 | Above. | Above. |
| Humanity | 3 | 4 | 4 | 5 | Nine equal cards of words. | A picture on each card. |
| Mission | 3 | 4 | 4 | 5 | Long reading with no picture. | The evening street that was drawn for it. |
| People | 3 | 3 | 4 | 5 | With no answer from the server the same yellow notice stands there four times. | Once, at the top. |
| Votes | 2 | 3 | 3 | 5 | A gray paragraph on quorum and trust before an empty list. | One line; the rest behind a press; an example of a vote when there is none. |
| Laws | 2 | 3 | 2 | 5 | Above. | Above. |
| Rules | 3 | 4 | 4 | 5 | Dates of changes stand before rule 1. | The dates at the end. |
| Donate | 3 | 4 | 4 | 5 | Three licences in the first sentence. | What a gift does, first. |
| Roadmap | 5 | 5 | 5 | 5 | Nothing. | |
| Devlog | 3 | 4 | 3 | 5 | Three lines of explanation, then cards of words. | A picture on the newest release. |

### System

| Page | Looks | Comfort | Ease | Same | Worst thing | Smallest mend |
|---|---|---|---|---|---|---|
| Settings | 2 | 3 | 2 | 2 | Above. | Above. |
| Theme | 4 | 4 | 3 | 4 | Opens on Icons, with a wall of sliders. | Open on Themes: whole looks to press, as pictures. |
| Menu | 3 | 4 | 4 | 5 | Six screens of page names. | Two columns on a wide screen. |
| Server settings | 4 | 4 | 4 | 3 | Two buttons in red near the top for a visitor. | Leaving a server goes to the end. |
| Servers you run (app) | 2 | 3 | 1 | - | SSH, relay, watchdog, tail logs. | Is it running, how full is it, restart; the rest under "For experts". |
| Bugs | 3 | 3 | 3 | 4 | Asks a newcomer for a severity and a category; a long error runs out of its card in the app. | "What happened?" and Send; the rest is optional. The line wraps. |
| Cheats (app) | 3 | 4 | 3 | - | Two switches before anything works. | One switch that does both, and says so. |
| Dev | 3 | 4 | 3 | 2 | For developers, and fine for them. | |
| Testing (app) | 3 | 3 | 2 | - | "Verify features Claude shipped". | "Try what is new, and say if it works." |
| Ops, Widgets (website) | 3 | 4 | 3 | - | For those who run a server or build pages, and fine for them. | |

### Only at the door

| Page | Looks | Comfort | Ease | Worst thing | Smallest mend |
|---|---|---|---|---|---|
| The website's front page | 5 | 5 | 5 | The cards' words are cut by the screen's end on a laptop. | The pictures a little lower. |
| Title screen (app) | 3 | 4 | 3 | The names of forty pages under Enter World. | The drawn one: the ship, one button, the corners. |
| Choose your language (app) | 4 | 5 | 5 | Nothing. | |
| What do you need? (`/start`) | 3 | 4 | 4 | It says the front page's words again before the search box one came for. | Begin with the search box and the seven buttons. |
| Download | 3 | 4 | 4 | Three paragraphs before the button's card. | A picture of the app beside the button. |
| Join, Add a friend | 3 | 4 | 4 | Plain, and clear. | |
| Page not found | 4 | 5 | 5 | Nothing. | |
| Privacy | 2 | 3 | 3 | Eight screens of small gray words (fifteen on a phone). | Keep every word; above it a picture of what the server sees and what it cannot. |
| Recovery through trusted people | 2 | 3 | 3 | Six sentences on how it works before anything to do. | A phrase cut in pieces, held by friends, as a picture. |
| Wallet guide | 2 | 2 | 3 | Fourteen screens, opened by three introductions that say the same. | One introduction; each chapter opens on a press. |

`/hi`, `/money` and `/accord` are addresses to share, no pages of their own: they lead on to the front page, Donate and the Library.
