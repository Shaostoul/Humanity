# Getting started with HumanityOS

This guide is for everyone. No technical background needed. It answers the six plain
questions, who, what, when, where, why, and how, so you can start with confidence.

*Checked against the code 2026-12-16: the settings and buttons it names (Chat's People and My code,
Settings > Account's Recovery through trusted people, Settings > Privacy's Pictures on mobile data,
Settings > Notifications' Stay connected while HumanityOS is closed) are where it says.*

(Finding your way around and the icon beside the clock checked against the code on 2026-12-16, the Game's
pages on 2026-12-31, and
the four corners again on 2026-12-31: the page each corner opens, the icons in a column down the
side from it, the tabs of the pages that share a button, the size, the language and the bell beside the
WIP badge, and System's **More** with each page's help and the choice of top bar in it (`data/gui/navigation.json`, `src/gui/pages/menu/`,
`web/shared/shell.js`). The words come from the app's own word list, `data/i18n/en.json`. Checked again on
2026-12-26: Game's pages, the guide beside each page, Find a setting, Size of everything, Developer mode, and the
language choice in Settings on the website; your character and your home in the game, with how a home's address works (`src/gui/pages/showroom.rs`,
`src/gui/pages/home_map.rs`, `crates/humanity-ship/src/home_cells.rs`); the lines at the top of a room, Peaceful or
Combat, giving a thing, the line for the shared world and the home of somebody who stays away; the picture settings, the
keys and what is said of flashing (`data/keybinds.toml`, `src/renderer/flash_guard.rs`). Again on 2026-12-31: the names Game
and Home in the menu, the question mark that shows every name, and the first minutes in a server's shared world
(`data/server/world_line.ron`, `data/server/homes.ron`, `data/ship/floor_map.ron`, `data/quests/getting_started.ron`).)

---

## What is it?

HumanityOS is a free set of tools for communicating, organizing your life, and learning
real skills, all in one place, that you actually own. Think of a mix of a group chat, a
notebook, a map, a marketplace, and a hands-on learning game, with no company in the
middle watching or selling you.

It comes in two connected halves:

- **The platform** the real tools: chat, encrypted messages, calls, tasks, notes, a
  marketplace, and more.
- **The simulation** a friendly game world where you learn practical skills (growing
  food, building, water and power, health) by doing them. What you learn there maps to
  things you can actually do in real life.

Both are tied together by **the Humanity Accord**, a plain-language constitution that
every honest server agrees to. It is the promise about how people (and AI) will be
treated here.

## Why does it exist?

Because poverty is not only a lack of money, it is a lack of capability: knowledge you
cannot reach, skills you were never taught, systems you cannot understand. HumanityOS
exists to hand those capabilities to anyone, for free, so people can help themselves and
each other. It is built to outlast any one company or founder. That is why it is
free and open source, under licences that keep every copy of it open: it belongs to everyone, now and in
the future.

## Who is it for?

Anyone. A family wanting to coordinate and learn to grow food. A community organizing
mutual aid. A person who wants private messaging they truly control. A teacher, a
homesteader, a neighbor, a curious kid. If you can use a phone or a browser, it is for
you. (AI agents are welcome too, as equal participants, see
[AI Participation](/library#ai-onboarding).)

## When can you use it?

Right now. The platform is live and you can use it today, though it is not yet in daily use by a community: development happens in the open and day-to-day conversation still runs on Discord. It is early and improving fast,
so you will see rough edges, that is part of building in the open. Nothing about getting
started waits on anyone's permission.

## Where does it run?

Wherever you are:

- **In a web browser** the fastest way to try it. Just open the site.
- **As a desktop app** for Windows, macOS, and Linux, with offline support and the full
  simulation.
- **On a phone.** An app for Android phones, still in testing, installed from the site's
  download page (not from Google Play); on an iPhone or any other phone, the website, which
  you can add to your home screen. The phone app has the everyday tools; the 3D world is on
  the desktop only for now.
- **On any server you trust** servers are meeting places, not owners. Your identity
  works across all of them, so you are never trapped on one.

Live site: [united-humanity.us](https://united-humanity.us)

### Guides for each device

Every install guide assumes you have never done it before. Where something cannot run, the row
says why, and whose rule it is. Every limit below is a platform holder's rule (the company that
makes the device or runs its store), not a law, so each could change. The research behind the
rows for the Steam Deck, Chromebooks and consoles, with its sources:
[the 2026-12-16 finding](https://github.com/Shaostoul/Humanity/blob/main/docs/reference/findings/2026-12-16-consoles-handhelds-and-chromebooks.md).

| Device | To use HumanityOS | To develop it |
|---|---|---|
| Any web browser | Open [united-humanity.us](https://united-humanity.us). On a phone you can add it to the home screen | |
| Windows 10 or newer | [The download page](https://united-humanity.us/download), Windows: a zip to extract, then open the program inside it | [Setting up Windows](/library#setup-windows) |
| macOS 12 or newer | The download page, Apple Silicon or Intel. The first time, macOS refuses to open it: close the warning, then System Settings, Privacy & Security, Open Anyway | No guide yet: a note at the end of [Setting up Linux](/library#setup-linux) |
| Linux, on a 64-bit Intel or AMD computer | [Install on Linux](/library#install-linux): from a Windows PC to playing, ending in one line to paste | The same guide, answering 2. By hand: [Setting up Linux](/library#setup-linux) |
| Android phones | The download page, "Install the phone app": from the site, not Google Play, and still in testing. The 3D world is on computers only for now | No guide yet |
| iPhone and iPad | The website, added to the home screen. Apple lets apps onto these devices only through its paid developer program (a platform holder's rule) | |
| Steam Deck | Switch to Desktop Mode, then follow Part 6 of [Install on Linux](/library#install-linux), answering 1. Then Steam's "Add a Non-Steam Game" puts it in Game Mode. It should run; it has not been tried on a Deck yet | |
| Chromebook | The website: Chrome there runs it. On an Intel or AMD Chromebook, Linux (off by default, in Settings) runs the app's pages, but Google supports no graphics acceleration for Linux apps, so the 3D world cannot run (a platform holder's design). ARM Chromebooks: the website | |
| Xbox, PlayStation, Nintendo Switch | No app: each console runs only software its maker approves through its own developer program (a platform holder's rule). Whether the website works in Xbox's browser has not been tried | |

## How do you start?

1. **Open it.** Visit [united-humanity.us](https://united-humanity.us) in a browser, or
   download the desktop app or the Android app from the site.
2. **Say who you are.** In the app's first window, type the name people will see and press
   **Join the community**. You must be 18 or older to join: joining says that you are, and nobody
   asks for a date of birth. The website makes your account the first time you open the chat. There is no
   sign-up form, no email, and no password stored on any server: your account is a key your
   own device makes and keeps. (You can also lock that key with a passphrase, in
   Settings > Account.) Have an account already? Press **I have an account already** and
   bring it here with its 24 words, or with the code your other device shows.
3. **Write down your 24 words.** The app's next window shows them when you ask. Write them
   on paper and keep the paper safe: they bring your account back on any device, and only
   you have them. Show them to nobody. You find them again in Settings > Account (on the
   website, under Security there).
4. **Say hello.** Join a channel and send your first message. The lines at the top of each
   room say what it is for: press them to fold them to one line, and again to open them. #help
   is the room for questions. Try a direct message, it
   is end-to-end encrypted, so only you and the person you are talking to can read it.
5. **Explore at your pace.** Set a profile, follow a few people, open the Library to
   read about the mission, or step into the simulation and plant your first garden.
   Meeting someone in person? Chat's People has **My code**, a QR code their phone's camera
   opens to ask to connect with you.

That is it. You are in, and you own it.

---

## Finding your way around

Everything in HumanityOS sits in one of four groups:

- **Life**: your real life. Your things and money, your home plans, notes, calendar and what
  you are learning.
- **Society**: you and other people. Chat, groups and organisations, rules and votes, and
  HumanityOS itself.
- **Game**: the game. Its own page shows the worlds you can play in, and the button that takes you in.
  **Avatar** is you: your character, what you wear and carry, your skills and your quests. **Home** is your home there, with its
  storage, garden, mining and vehicles. **Workshop** is where you make things. **Colony** is the place
  your home stands in.
- **System**: how the app itself works. Its settings, the servers you run, and the developer's
  tools.

The bar at the top of the window can show these three ways. Pick one in Theme > Menu and corners,
under **Top bar**, or under **How buttons show** at the end of the Menu (with the four corners there
is no Menu button: press **More**, the icon above the question mark at the end of the column under System,
top right, and it is at the end of the list that opens):

- **Two rows** (what the desktop app starts with on a computer): every section along the top, and the pages of the
  one you are in under it. It needs a wide screen.
- **Menu and path** (what a phone shows): one row with Back, Forward, the Menu button and
  where you are.
- **Four corners** (what the website starts with on a computer): Life top left, System top right, Game bottom left and
  Chat bottom right, each in its own colour. Beside Life stand the date and time (press them to
  open the Calendar on the day they show; with Settings > Look and language > Time zone set to UTC, the
  clock writes UTC after the time), then Back and Forward. Three
  corners open a page of their own: Life opens your Profile, System opens Settings and Game opens the worlds you can
  play in.
  **Chat** opens the chat in a box at the bottom right of whatever page you are on, and closes it again
  (Alt+C does the same); a small dot on it means a conversation is unread. Each part's other pages are icons in a column
  along the side of the window, down from a top corner and up from a bottom one; the pages about you and other people
  (Society) stand above Chat. Each icon has its name under it (in a
  small window the icons stand alone). Rest the pointer on one to read what it is for. If you would rather have only the
  icons, or only the names, choose so under **How buttons show**. Pages that belong together share one icon, and slanted tabs in the top bar,
  after Back and Forward, go between them (in a narrow window they are a row under the bar): for your
  notes press Planner, then Notes; for a how-to, Library, then How-to. On a window too low for all of a part's icons, the last one is **More**, which lists
  every page of that part; System's opens with the **title screen**, the app's first screen (on the website, the front page). Beside Game a door takes you straight
  into the world, as the character you played last (on the website it opens the Download page).
  The **bell**, at
  the top right, is yellow while there are notices you have not opened, and black when
  there are none. The number above it counts those from people, the number below it those from the game.
  Press it to read them in the chat. A short message, such as "Theme saved", comes out to the left
  of the bell and goes away by itself. Buttons light up with an outline under the pointer, and Tab
  goes from each corner along its column. The small yellow **WIP** band beside
  System is the unfinished-software warning: press it to read what that means. Beside it stand
  how large everything is and the language in use (both below). System's column always ends in **More** and a **question mark**. More's list closes with **Help**
  for the page you were on and
  **How buttons show**, where you can choose another top bar. The question mark shows the name of every button on the screen at once; press anywhere
  and the names go away. The **?** key does the same. On a phone (the app or the website) the bar stays one row, but each part keeps its colour: the Menu opens on four big buttons, Life, System, Game and Society, placed as the corners stand on a computer, and each page shows its part's colour at the screen's edges.

**To make everything larger or smaller**, press the button that shows a number like **100%**. With the four
corners it is beside the WIP band, top right; with the two rows it stands near the right end of the bar; on a
phone, or with Menu and path, it is at the top right of the Menu page. Press minus, plus or one of the
sizes: the change shows at once, on every page. The same choice is in Settings > Look and language > Size of everything.

**To change the language**, press the button just left of it, which shows the language in use in short
(**EN** for English). Its list gives every language by its own name, and the words change as soon as you choose one. The same choice
is in Settings > Look and language > Language.

**Each page explains itself.** On a computer, a page's guide stands beside it, at the right. **Fold** puts it
away, and the **Guide** tab at the right edge of the page brings it back; each page remembers what you chose. In a
small window, and on Chat, Maps, Roadmap, Studio and Watch, it starts folded. On a phone it is in the Menu, under
Help.

**To find a setting**, open Settings and type a word for it in **Find a setting**, such as *size*, *sound* or
*mouse*. Press the one you want and the page goes to it. If everything looks too small, the setting is
**Size of everything**: it makes the words, the buttons and the menus larger together. (In the desktop app, Ctrl
with + or - does the same on any page.)

**For shorter menus** in the desktop app, turn off **Developer mode** in Settings > Look and language. The pages for the
people who build HumanityOS, such as Dev and Testing, leave the menus. Bugs stays, so you can always report a problem.

## Your character and your home in the game

The game itself runs in the desktop app on a computer. Two things are yours to choose before anything else.

**How you look.** Press **Avatar** (with the four corners it is the icon above **Game**, at the bottom left), press **New
character or look**, then **Edit look**. In your home, the mirror over the basin opens the same page: stand in that room and press E.
Your character stands in the middle; drag to turn it and use the wheel to come closer. Each corner of the window opens a panel
beside it, and **Undo** at the bottom takes your last change back:

- **Face** starts with made-up people from all over the world (**Start from somebody**). Click one to start from them, or up to
  four to mix them like a family. You can take only their face, skin, hair or body. Under them are your eye color and sliders
  for every part of the face.
- **Body**: a female or male body, your height and build, your skin color and how old your skin looks (**Skin's age**), and
  sliders from the neck to the feet, down to each muscle.
- **Hair**: the hairstyle and its color, brows and lashes.
- **Clothes**: what you wear, piece by piece or as a whole set, and armor plates for the thin space suit that everybody wears
  under their clothes. They change how you look, not how well you are protected. The wardrobe in your home opens the same
  panel: stand near it and press E. Under **Whole sets**, **Sealed suit** puts on the suit's helmet, gloves and boots with
  one press, and takes off your top and trousers.

**Which home is yours.** The Home page starts with a map of the homes on the ship. Free homes are pale, taken ones
amber, yours is pink. Click a free one, or find it without the map under **Find a home**, by its number, by its street and
house number, or from the list. Then press **Live here**. Everything in your home comes along.

- In a world of your own you can do this at once. On a server, joining gives you no home: you come in as a guest and pick one
  yourself, on the Home page or on the map in the first town's square. There, look at a free home and hold the key shown for three
  seconds. After that you can move once a minute.
- A server's owner opens the homes first. Until then everybody there is a guest, unless the owner holds a home for them.
- Every home has a number on its ring, and 1 is the nearest to the first town hall. Type a number and the map shows that home. If it
  is taken, the page offers the nearest free number. Some numbers are kept for a prize, and the map says so.
- While the ship is still being built, a server's homes may be reset later, and the page says so above **Live here**. Then you
  pick a new one; what you built there and what you carry are kept for you.
- When every home on a server is taken, the page offers you a bunk in the barracks, if the ship has one free, or a place on
  the list for the next ship.
- The same map is on the website, on [its Home page](https://united-humanity.us/your-home). You need no app for it, only
  the key that Chat makes in your browser.
- The map never says who lives in a home.
- **Who may come in** is under **Household** on the Home page: **Nobody**, as every home starts, **Friends** or **Everybody**.
  Visitors look round; they take, move and build nothing. They see your real rooms, also while you are away, because the server
  keeps a copy for them, without your name and without the rooms you keep closed. While only some people may come in, that copy
  is sealed and the server cannot read it. It is deleted when you shut your home.
- **Show your home**, under the map, puts a copy of your home where others can walk through it. The How-to page has the steps:
  "Show your home to others".

### Your first minutes in a shared world

Every server has a world that all its people share: one great ship, with streets, parks and town squares. To go in, press
**Game** in the menu and press **Play** on the server's card, or **Continue** if it stands large at the top.

- **You may have to be verified first.** Our own server, and any new one, lets in only people who have its **verified**
  badge. Until you have it, the game says whom to write to: say hello in any room of the chat, and where you found us.
  Everybody can read what you write there. Meanwhile your own world is yours to play in, and the chat is open to you.
- **Coming aboard.** You see the ship's name on a plain picture while the town round you is put up, for about 18 seconds at most.
- **You arrive as a guest**, in the first town's square, at a glowing map of the whole ship laid in the ground. Every home is a
  small light on it. Once you have a home there, you arrive at that home instead.
- **Your first quest is Around the Ship**, here and in a world of your own, where you begin on the same square. Look round you, see
  yourself in the mirror, say hello, eat a free meal in the mall's food hall, sit in the garden on the town hall's roof, ride the
  tram, and go and see a home. Nobody has to do any of it. A line on the floor shows the way; **Avatar > Quests** has the switch
  that turns it off. The quests done at home come after it, and wait until you have one.
- **Your name.** Only your friends see it over your head, until you choose otherwise in Settings > Safety, in the row **Your
  name in the world**. To everybody else you are "Somebody".
- **Somebody bothers you?** Face them and press E. The card that opens has **Block** and **Report**, and both work for a person whose
  name you cannot see too.

### Finding a home by its address

An address such as **3 Street 16** is a house number and a street.

- **The streets** run round the ship's ring and are numbered from its glass front: Street 1 is the first behind the glass. **Main
  Street** crosses all of them.
- **The house numbers** start at Main Street and go up as you walk away from it, whichever way you walk. On one side of Main
  Street they are 1, 2, 5, 6, 9, 10 and so on; on the other side 3, 4, 7, 8, 11, 12 and so on.
- **Odd and even** face each other across the street: even numbers are on the side nearer the glass front, odd numbers on the
  other side. A number is missing where a park or a public place stands.

So to find 3 Street 16 on foot, walk along Main Street until you come to Street 16. The name of the street you stand in is at the
bottom left of your screen. Number 3 is the first house on one side of Main Street, across from number 4; numbers 1 and 2 are on
Main Street's other side. A small board beside each front walk shows the home's number on the ring, large, and
its address under it. The easy way is to let the app lead you: on the Maps page, type
"3 Street 16" in **Find aboard**, choose it, and press **Guide me**.

**The coloured lines on the sidewalks** lead to five places without the map: a green vine to the nearest park, turquoise arrows to
the town hall, pink rails to the tram, orange lightning to the reactors, and red little houses to your own home. Only you see
the line to your home. They lie on the streets round each town centre, and wherever a way goes from there, and they glow after
dark. With **Surface marks** in Settings > Graphics on Off, there are no lines.

## The icon beside the clock (computers)

On a computer, HumanityOS puts its icon beside the clock (Windows calls this the notification
area). Click it to play Project Universe, the game. Right-click it to open Chat, lock or unlock
your identity, mute everything for 1 hour, 8 hours or until you unmute, or quit. A dot on it
means notices you have not opened yet. If the game ever stops unexpectedly, the same menu offers
to start it again, start it with the simplest settings, open the crash log, or report the crash.

Three choices in Settings > Notifications decide how much of HumanityOS stays running:

- **Show HumanityOS in the notification area** (on unless you turn it off) shows the icon.
- **Keep HumanityOS running in the background** (off unless you turn it on): after you close
  the game, HumanityOS stays beside the clock, so it can tell you when messages arrive. Off,
  closing the game ends HumanityOS.
- **Stay connected while HumanityOS is closed** (off unless you turn it on) keeps your servers
  connected in the background, so direct messages and mentions still reach you as notices. It
  uses a little memory and almost no processor time.

In Settings > Account, **When I sign in to this computer** chooses what starts with your
computer: Nothing, HumanityOS in the background (just the icon, no window), or HumanityOS, open
on the Boot page.

Some Linux desktops show no icons beside the clock, such as GNOME without its AppIndicator
extension. That is the desktop's own rule: there HumanityOS cannot keep running in the
background, since nothing would show that it does, so it ends with the game.

The whole story, line by line: [The icon beside the clock](/library#the-icon-beside-the-clock).

## If the game runs slowly, or you want a better picture (computers)

Everything about the picture is in **Settings > Graphics**. The line under each control says what you will see
differently, and what it costs on this computer: go into the world once first, so that it can be measured.

**To make the game faster**, change one thing at a time, from the top of this list:

1. **Render scale**, under **Image**. Quality, Balanced and Performance draw the world smaller than your window and
   build it up to its size, which costs a little sharpness; the menus and the text stay sharp. It shows only while
   **Anti-aliasing** is on Temporal, as it is unless you changed it.
2. **Room light shadows**, **Near shade**, **Surface relief**, **Surface reflections**, **Surface marks**, **Water surface**
   and **Light in the air**, under **Light and sky**: choose Simplified or Low, or Off. **Leaves and grass in the light** and
   **The ship's outside**, in the same part, have a Simplified level too.
3. **Effects** (Light, if the game slows down near smoke, rain or fires) and **Townspeople** (fewer people on the town
   square), in the same part.
4. On a planet: **Cloud quality** in the same part (Low is a flat painted cloud deck; from Medium on, the clouds are heaped and
   you can fly up to them), and under **Detail distances by item type** how far off trees are
   drawn as 3D models, and how many at once.

If the game keeps stopping, right-click its icon beside the clock and choose **Start with the simplest settings**: that
changes one run of the game, and your own settings are kept.

**For the best picture**, press one of the **Presets** at the top. **Everything at its best** stays chosen: each
setting is at the highest level this computer can hold, also after an update brings a higher one. What you change
yourself stays as you set it, and is listed under the buttons. Press it again, and your own settings are back.

**Under Image** you also choose how bright the picture is, whether it takes your eyes a moment to get used to the light,
**Colour look** (Warm, Cool, Soft, Vivid or Old photograph) and **HDR display**, for a display with HDR turned on in
Windows' display settings; the line under it says why when it is not in use. **Depth of field** and **Motion blur** are
off until you turn them on; motion blur can make people feel ill. Under **Light and sky**, **The ship's roof by day**
makes the glass over the ship's streets clear, a pale blue sky or milk glass. Under **Detail distances by item
type**, **Glowing plants** says how strongly the grass beside the ship's streets, and the leaves and flowers near the town
centres, shine after dark.

## If HumanityOS will not open after an update (computers)

HumanityOS updates itself, and it keeps the version you had before. If the new one does not open, or closes
again by itself, you can go back:

- **Open HumanityOS again.** On Windows it asks at once whether to go back when the new version's file is missing
  or damaged. On every system it asks at the third try, when the new version closed by itself each time.
- **From the icon beside the clock**: after it has closed by itself twice, right-click the icon and choose
  **Go back to the version before**.

It always asks first, and its buttons name both versions. When you choose to go back, it first makes a copy of your
files, saves and messages; **Settings > Updates** then shows in which folder. What you made with the newer
version stays on your computer, but the older one may not be able to read all of it; that is what the copy is for. The
version you went back from is not installed by itself again.

**If nothing opens at all**, download the version you had:

1. If the icon of HumanityOS stands beside the clock, right-click it and choose **Quit HumanityOS**.
2. Open [the list of versions](https://github.com/Shaostoul/Humanity/releases), and find the one before the version
   that failed.
3. Press **Assets** under it, and download the file for your computer: `HumanityOS-windows-x64.zip` on Windows.
4. Extract it into a new folder. What you do next depends on where HumanityOS keeps your things:
   - **In your own user folder**, as it does unless you changed it: open the program in the new folder. It finds your
     account, your settings and your saved games.
   - **Next to the app**, if you chose that: do not open the program in the new folder, because it would start without
     your account. Delete the folder `program` in your old folder, if there is one: it holds the version that failed.
     Then copy everything in the new folder, folders too, into your old folder, let your computer replace the files
     that are there, and open the program in the old folder.
5. Straight away, go to **Settings > Updates** and under **When a new version is found** choose **Ask me first**, so
   that the version that failed is not downloaded again. When a newer one than that is out, take it, and choose
   **Install by itself** again if you like.

Then please tell us which version it was, on the Bugs page, so that it can be held back for everyone else.

---

## Good to know

- **Your private messages are truly private.** The encryption is post-quantum (built to
  stay safe even against future quantum computers). The server stores only scrambled
  text it cannot read.
- **If you lose your device,** your 24 words bring your identity back: write them down and
  keep them somewhere safe. If you lose them too, friends you chose beforehand can help: in
  Settings > Account > Recovery through trusted people (on the website, /recovery) you pick a few
  friends, and each keeps one locked piece of your recovery phrase that only they can open. It
  takes as many of them as you chose, together, to put it back, and they check it is really you
  by calling you or seeing you before they help. Set it up while you still have your device.
- **On a phone with prepaid data,** pictures you send go at phone size with their hidden
  details (where it was taken, the camera, the time) removed, and on mobile data pictures in
  the chat wait for you to tap Load (Settings > Privacy, "Pictures on mobile data"). A message
  you write with no signal waits and goes when the connection comes back; a small check mark
  beside the time means the server has it.
- **Messages while the Android app is closed** reach you only if you turn on "Stay connected
  while HumanityOS is closed" in Settings > Notifications (off by default, because Android
  then shows a notice in the bar for as long as it runs). A notice says who a message is
  from, never what it says unless you choose that.
- **A fight can hurt you only where Combat is chosen.** The first row of Settings > Gameplay is
  **Peaceful or Combat**, and you start in Peaceful: whoever takes too many blows rests for half a
  minute, and nobody is hurt or dies. (Hunger, cold, falls and wild animals can still hurt you, as
  their own rows there say.) On a server its owner chooses for everybody. The
  gear on the server's card, on the **Game** page, says which it is before you go in,
  and in a Combat world the word COMBAT stays on the screen. There, other people can hurt you too, but
  never at a home.
- **Nobody can take your things from you.** You can give them: hold T to put down what is in your
  hand, and press E to pick up what lies there, or press E at a person to hold something out to
  them. The how-to "Give somebody a thing in the game" goes through it.
- **The shared world can be full.** Then you stand in a line: the screen says your place and about how
  long it takes, you play in your own world meanwhile, and at your turn you press **Go in**. The chat
  never has a line.
- **If you have a home on a server and stay away for more than a month,** it can go to somebody else,
  but only when every home there is taken. What you built is kept for you, and you get it back with
  your next home. Signing in to that server counts as being there, in the chat too. The time is the
  server owner's to choose.
- **If you are hit in the game while a page is open,** the app shows it for 3 seconds: the
  screen's edges glow and every outline turns the alert's colour (red pulsing by default). Pick
  another style in Theme > Movement: Pulse yellow, Flash white, **Solid (no motion)**, a steady
  colour for anyone bothered by flashing, or None (sound only). Two sliders set the glow's strength
  and depth, and **Test attack pulse for 3s** shows it. Turning Animations enabled off holds every
  moving colour still.
- **The keys of the game:** hold **F1** to see the keys that work where you are. Three that are easy to miss: **L**
  turns on a light you carry (a small flashlight if you have no other), **F12** saves a picture of the screen, on any
  page too, and **P** opens a camera to photograph the world with. Your pictures go to a HumanityOS folder in your
  Pictures. Change any key in Settings > Controls.
- **If moving or flashing pictures trouble you,** turn on **Reduce motion** in Settings > Look and language: your view stays
  steady as you walk, hot air and blasts no longer bend the picture, and lightning is a slow glow. **Soften
  flashes**, in the same place in the desktop app, lets bright flashes come up slowly, such as the burst of light when you wake
  after dying; Reduce motion does that too. With them on or off,
  the game's own effects never flash more than three times in a second, and a film that flashes quickly gets darker
  for a moment; on the website, up to three flashes can come through first. Stripes and patterns in a film can cause
  seizures too, and the app does not stop those.
- **Stuck or curious about a word?** The app has a built-in glossary and plain-language
  hints. You are not expected to already know any of this.

## Next steps

- Find your way around: **[every page of HumanityOS](/library#every-page)**, what each is for and where
  it is. Each page's own guide stands beside it on a computer, and is in the Menu, under Help (with the
  four corners, under **More**, the icon above the question mark in the column under System).
- Read the fuller story in **[ONBOARDING.md](/library#onboarding)**.
- See what is coming in **[the roadmap](/library#roadmap)**. The Roadmap page (`/roadmap` on the website) shows it as a
  path through space with a world for each thing: press a world to read what it is, or press **As a list** for plain
  words.
- Want to run this for your own community? **[Self-hosting](/library#self-hosting)**
  takes under 10 minutes.
