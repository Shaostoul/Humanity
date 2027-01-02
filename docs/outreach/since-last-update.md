# Since the last public update

A running list of what has shipped since the last posts went out, kept so the
next update can be written from it without digging through the logs. The last
posts were the update of 16 November 2026
(`docs/outreach/posts/2026-11-16-update.md`, v0.1558.0 to v0.1564.0, with v0.1557.0 in one line).
When the next update is written, move this list into it and start a fresh one.

Each line is written the way a player would hear it; the release notes and
`docs/history/` hold the detail.

## Shipped

### v0.1565.0 (20 November 2026)

- The family home's beds stand against their head walls, nightstands flush beside them; living rooms and studies get a picture rail.
- A mining drone's haul no longer trains Mining.
- Every website page checked on a small phone: Calendar, Inventory, Tasks, Settings, Maps and the Calculator no longer cut controls off.
- Both public servers open their call forwarder, and each names itself as the place to connect.

### v0.1566.0 (20 November 2026)

- A server that was never told its own name no longer sends callers to another server's call forwarder; it says plainly which setting to add.
- A server that was never told which websites may use it now allows only its own pages, never another server's.
- The website no longer runs any script written inside its pages, so a script slipped into a page cannot run.
- Emoji pictures come from our own server (OpenMoji), so no outside company sees who is chatting; the reaction picker credits OpenMoji, and the heart reaction shows as a picture again.
- A written content policy says what is never allowed and how to report it, with the six steps both servers follow for child sexual abuse material; it is in the Library and linked from Settings > Safety and the website's footer.
- The wallet's key is made from your recovery phrase under its own label, so exporting it can never hand over your identity or your messages.
- Sealed messages written with accented or non-Latin letters are padded to the same sizes as plain English ones, so their size says nothing about the language.
- The post-quantum code is now checked against the official US government test vectors, in the app and on the website.
- Written music: the Music page can play written pieces on our own instruments, starting with the Ode to Joy.
- Developers on Linux can run the project's test tools; the checks run on Linux for every change.
- Moderators can "hide and keep" a report about child abuse material: it disappears everywhere at once, a copy is sealed so only the server's owner can open it, kept a year and then deleted, and every step is signed and logged. Nobody, the owner included, gets a button to view it.
- Even if someone slipped markup into a page, the website now ignores any button action the page did not write itself.
- The Music page plays Für Elise, Grieg's In the Hall of the Mountain King (his piano arrangement) and the first movement of Beethoven's Fifth, with repeats, grace notes and dynamics.
- Every open-source library inside the app now has its licence and copyright notice in the download and on the Credits page.
- The simulation gives the same result every time for the same starting point, so the game's checks can trust it.
- The Windows download's shader compiler (the part that makes startup fast and draws the clouds) is now built by the project from Microsoft's open-source code, with its licence beside it, instead of copied from a Microsoft kit whose licence did not allow passing it on.

### v0.1567.0 (21 November 2026)

- The servers' database library is updated, closing a published security flaw in it; the server program also got smaller by dropping two pieces it never used.
- The desktop app shows emoji as the same OpenMoji pictures the website does, in messages, reactions and the reaction picker.
- On dark themes every emoji gets a faint light outline, so dark-edged pictures stay readable, in both apps; it can be adjusted or turned off on the Theme page. The reaction panel no longer stutters the first time it opens.
- The phone app starts in about a second (it no longer builds the 3D world it does not show) and redraws only when something changes, which saves battery. The download page shows the phone app's install steps once a release carries it.
- The desktop app opens to its pages in about a second instead of ten: the 3D world is prepared when you go into a world, with a card saying what is being prepared. Settings > Graphics lets you prepare it in the background or at start instead.
- The phone app keeps your key in Android's own key store, sealed by a key the phone's secure hardware never lets out, and can stay connected to chat while closed, with notices hidden on a locked phone.
- The Music page is rebuilt: a Now playing strip with Like, a mixer with Mute, Solo and real level meters, 20-second previews from the genre and mood cards, the pieces you heard kept with Clear, click a bar to play from there, and save or open MIDI and MEI music files.

### v0.1568.0 (21 November 2026)

- A new homestead offers eight survival quests that teach real skills: drinking enough water, eating enough, sleeping, clean hands, first aid with oral rehydration salts, and growing and eating your own lettuce. Every figure a quest teaches names its source.
- Energy no longer drains while you sleep, and a normal day ends tired but not fatigued.
- Every gram you harvest counts: a harvest smaller than one item is kept toward the next, so a radish grower gets radishes.
- The Music page plays any piece as retro FM synth, solo piano or (for MIDI files) the instruments the file asks for; swing, intensity and A = 432 / 440 are on the page; composed pieces are planned as a whole, with a build, a climax and the theme's return, in lengths up to 60 minutes.
- The desktop's pages no longer stall before Play, and the progress card while the 3D world is prepared stays smooth.
- Text sent by a server or another person can no longer crash the app or a server's connection handler.

### v0.1569.0 (22 November 2026)

- A server has one owner, claimed from the desktop app with a one-time code from the server's own log; reports kept under "hide and keep" open only for the owner (and a successor the owner names).
- Handing a server over happens only in the desktop app, checked on your own device; the website says why it cannot do that.
- The app's own messages carry their own mark, server lines say "From this server", and names like "System" are refused.
- The Music page has one list (written pieces, composed pieces and endless stations) with Up next, shuffle, repeat and a player bar at the bottom with drawn icons; danger music still breaks in.
- Cooking is a real activity (heat, time, doneness, real food-safety temperatures), and preserving teaches drying and canning from the USDA tables, with botulism fatal in Realistic unless a medbay treats it.
- The bedroom mirror reflects the room and your own body, even in first person.
- Each server declares its gameplay rules; united-humanity.us plays Forgiving.
- A home's figures count only its own household's machines; the Library tells the ship's story, and General Services has a Medbay and Barracks.

### v0.1570.0 (22 November 2026)

- Every signed request and sign-in names the server it was made for and is good only once, so a server can never use your signature at another server as you.
- A home node's owner comes in by their own door, which strangers cannot reach or flood; a public address, the local network and a Tailscale network are the owner's choices.
- The Donate page shows what donations bring in each month against what the project costs, each figure dated, kept current by the server's owner from inside the app.

### v0.1571.0 (22 November 2026)

- The phone app stays clear of the keyboard and of Android's own buttons; the recovery phrase shows its words numbered 1 to 24 with any misspelled word in red.
- Every passphrase, PIN and token box has an eye to show what you typed, in the app and on the website.
- The app's own messages can never carry a server's words, on the desktop and the website.

### v0.1572.0 (23 November 2026)

- The phone app attaches pictures and files through Android's own picker, and every window fits the phone's screen.
- The chat page drops the Live strip (going live is on the Studio page) and keeps a long room description clear of Copy link.

### v0.1573.0 (23 November 2026)

- On a phone, Chat opens on your last room or #global, a tapped room always opens, and the rooms list has a Close button; the desktop's shortcut help no longer shows on phones.
- A new install's music starts at a third of full volume.

### v0.1574.0 (28 November 2026)

- The phone app updates itself: a line at the bottom of every page offers a new version, the app downloads it and checks it, and Install hands it to Android, which asks you to confirm. The desktop pages show the same line.
- Chat fits a phone: one header row, one More, and the message box on its own full-width row; the rows above your messages went from about a third of the screen to a sixth. The website matches it.
- Every page a tester meets fits a phone: buttons and boxes big enough for a finger, boxes kept above the keyboard, and the unfinished-software notice a few lines tall instead of a narrow column.
- One Market for listings and trades: your trades in progress at the top, Make an offer on a listing to start one, finished trades in a history. The website's Market now signs in, so its listings reach the server.
- The bedroom command center: nine live screens on two walls of the game home, and a Ship status page for the home's power, water and air.
- united-humanity.us runs Debian 13, like public.guide, and accepts only modern encrypted connections.

### v0.1575.0 (29 November 2026)

- The phone app installs its own updates: by itself on Wi-Fi while you are away from it, never while you have unsent words, checked against the release's signed record first; on mobile data it offers the update with its size.
- Home: one page under Game shows your whole game home, what needs you in the world, then crops, animals, water, power, air, storage and machines in plain words.
- Servers keep room for their members during a flood, count sign-ins per account by role, and ask newcomers for a small puzzle only while under attack; a shared address (a school, a carrier, Tor) is no longer locked out by one neighbour holding sockets.
- The game computes exactly the same on Windows, Linux and arm64, the groundwork for your home running on a server.
- The server now comes for 64-bit ARM (Raspberry Pi and Arm servers), with measured requirements in the self-hosting guide; the installer no longer assumes it is the project's own server.
- Finger-sized top menu on a phone, the website Market fits a phone, honest words on sell orders, thirteen new glossary terms.

### v0.1576.0 (29 November 2026)

- Phone updates download only what changed (a typical release about 11 MB of page files, or the 43 MB program alone, instead of the whole 169 MB app), pick up where they stopped after a dropped connection, and the project can hold back a bad release on every device with a signed notice.
- Your home: every control, on the walk-up card in the world or on the Your home page, goes through one set of rules; new keep targets, on and off switches and heater thermostats; only the owner can act on a home, and what you set is saved with your world.
- About 2,900 lines of code nothing used are gone, and a check stops new unused code piling up.
- Server owners can open an optional Tor onion door that counts each Tor circuit separately for flood limits.
- Direct messages are now pinned byte for byte on both the app and the website, and the key schedule for forward-secret messages is built (not yet in use).

### v0.1577.0 (30 November 2026)

- The phone app is made for everyday use, for a village that may adopt it: one top row on a phone (Back, Forward, Menu, where you are, the bell) and a full-screen Menu listing every page with large rows; Android's Back button closes it.
- Messages reach a phone while the app is closed (offered once at setup, off unless chosen), and tapping a notice opens that conversation.
- A People list and "My code", a QR code a phone camera can scan to ask to connect; Add and Invite to a group on a person's card.
- Pictures go at phone size with their hidden details removed, wait for a tap on mobile data, and messages written offline wait and go when the connection returns.
- A server's join link asks before joining; a phone that cannot draw the app says so and offers the website chat; voice calls work in the phone app.
- Links to your other pages show each site's real logo; each server can say who runs it and which privacy regulator to complain to.
- The website costs about a third of the data to load.

### v0.1578.0 (30 November 2026)

- Pictures you share keep only what they need to show: hidden extras some phones and cameras add (a second picture or short video after the picture, camera location, content credentials, device-identifying colour profiles) now go, in the app and on the website alike.
- A small crafted picture from someone else can no longer make the app grab hundreds of megabytes and close on a cheap phone: every picture opens under a strict memory limit.

### v0.1579.0 (1 December 2026)

- Your settings and identity are protected: automated test runs can no longer reach anyone's real settings, and if a save would ever drop your identity the app keeps a copy first.
- Hold buttons work with a finger: holding "Show the words" for your recovery phrase on a phone no longer stops a quarter of the way.

### v0.1580.0 (1 December 2026)

- Your identity lives in a file of its own that only identity actions write, so changing a setting can never touch it; if one ever goes missing while a kept copy is on the device, the app offers it back at start.

### v0.1581.0 (1 December 2026)

- Nothing you do while the app is still signing in to a server is lost any more: it waits and goes once you are signed in, in both apps.
- The website on a phone shows the same one-row bar and full-screen Menu as the phone app.
- The Library's pages about HumanityOS itself are checked against today's app and brought up to date.

### v0.1582.0 (2 December 2026)

- The phone app asks Android to allow notifications on its own, so messages reach the lock screen and the notification bar.
- A direct message's menu on a phone starts with Call; Android's Back closes the People list and My code before leaving the chat; "Who can reach me" opens on the first press; the keyboard comes back when you tap the text box.

### v0.1583.0 (2 December 2026)

- Calls on the phone app connect, with sound both ways. A call nobody answers ends after 30 seconds, and a call to someone offline says so at once.
- The website's direct messages have a Call button; a person on several devices keeps their name; "Send a file" fits a phone's screen.
- Every long list keeps scrolling after a flick, and the lock-screen line is on by default (it says only that something new arrived).

### v0.1584.0 (2 December 2026)

- Muting a call stops your microphone completely: unmuting can no longer send what you said while muted. Music and background sounds stay silent during calls.

### v0.1585.0 (2 December 2026)

- Calls hold a moment of the other person's voice before playing it, so late packets no longer cut to silence with a click (meant to stop the chirps heard on the phone during calls).

### v0.1586.0 (2 December 2026)

- Calls on the phone app use Android's own echo canceller, noise suppressor and volume levelling (Android 9 and later).

### v0.1587.0 (2 December 2026)

- The desktop app cancels echo in calls and voice rooms, on by default with a switch in Settings, and its default noise filter (WebRTC noise suppression) uses no AI; RNNoise stays as a choice, and every filter says whether it uses AI.

### v0.1588.0 (5 December 2026)

- A second or third call works like the first; lost voice packets are repaired from the next packet's spare copy or smoothed over; the website keeps you muted when a call connects and shows it.
- Phone updates download only what changed again, checked against the same publisher before they are used.
- Swipe typing, suggestions and emoji type into the phone app's boxes; password and recovery phrase boxes tell the keyboard not to learn them.
- Reopening the phone app soon after closing it starts fresh instead of hanging on the logo, and Stay connected comes back by itself after a restart or an update.
- Send my log: a copy of the app's log, with personal details taken out, sent to a helper in a direct message.

### v0.1589.0 (8 December 2026)

- The desktop app draws 159 writing systems from bundled Noto fonts, beside Latin, Cyrillic and Greek; Arabic and Hebrew read right to left with the cursor where you expect, and Thai, Lao, Khmer and Burmese wrap between words.
- Chinese, Japanese and Korean use your computer's own fonts, each in its own style; the twelve scripts that have no font yet are named in words under a message instead of showing boxes.
- No emoji is a box any more, and names and text boxes show emoji as the pack's pictures.
- Send my log also sends the run before this one and the crash record, so it helps after a crash.
- Every connection the app makes uses post-quantum TLS; the interface, graphics, cryptography, networking and maths libraries moved to their current versions, keeping the look you had.

### v0.1590.0 (16 December 2026)

- The desktop menu's four corners are finished for this round: named sections, a WIP badge on what is still being built, a clock at the end of Life's corner and a door into the world at the end of Play's.
- HumanityOS now runs as two programs: a small base service in the background keeps you connected and brings your notices, so closing the game no longer cuts you off.
- If the game crashes, the base service offers to start it again, start it with the simplest settings, or report the crash; you choose whether HumanityOS starts when you sign in.
- The "Public visitors get previews only" setting is gone: it promised previews while anyone could get the full originals.
- A file dropped into the developer request folder only works in a developer's own test sandbox.
- Server Settings shows a refusal as a problem, not a green tick, and a Calendar change made during a save still reaches your other devices.
- Construction, Server Settings, Files, Chat and Settings give every control a plain-language hint.

### v0.1591.0 (17 December 2026)

- The Donate page's questions open again in the desktop app when you click them.
- A new question on the Donate page, in the app and on both websites, says which coin is the one named after HumanityOS: HOS on Pump.fun, at the address AzcCv3gSfkBag43jLMsfXEv3UiHy9BDFnVDPMFVGpump. Someone else created it; Shaostoul receives its creator fee and holds some. Buying it is not a donation and not an investment in HumanityOS: nothing is promised about it, its price can fall to nothing, and HumanityOS sells no coin or token of its own.

### v0.1592.0 (18 December 2026)

- The desktop app gets its own Mission, Rules, Roadmap and Devlog pages, like the website's; Civilization is folded into Mission, and the Humanity page is a set of cards, one for each page in its row.
- The four corners menu is finished: buttons light up clearly under the pointer, Tab goes round the corners in reading order, nothing overlaps in a narrow window, and the website has the four corners too.
- Your notes are kept encrypted under your identity, no longer in plain text, in the desktop app and on the website.
- The Identity page's Look up asks the server about an identity, and the desktop Wallet no longer shows a payment as sent when nothing was sent: it points to the website's Wallet, which sends from the same wallet.
- Every size of colony ship stands at full size beyond the world ship: press F9 in the game to fly out to them, Z to cut them open, X to switch between zone colours and materials. The Maps page's Compare ships shows them all side by side.
- Moderation typed in chat, and the moderation buttons on a profile, are recorded in the admin log.
- The servers' certificates renew without stopping the site.

### v0.1593.0 (18 December 2026)

- Your home now stands on the generated colony ship, a homestead round its own lift on the 1,000,000-home ring.
- Under it, 18 m below the floor, is the home pod with the home's machines and stores, and the lift rides down to it.
- Step or fly outside the ship and it stays where you left it; a bookmark beside it brings you back beside it, and Return home always puts you aboard.
- Pressing a note's words or a switch's words works again.
- The website's notes are back in the backup and the sync between your own devices, still sealed so only your identity opens them.
- The website's notifications reach you with no tab open, once you have turned them on; the website's bell counts direct messages too, and its folded footer no longer covers the window.

### v0.1594.0 (19 December 2026)

- The bell is now the chat button: a chat box at the bottom right of every page, with your notices as a place in the chat.
- The four corners say each thing once: Back and Forward beside Life, a corner with one page opens it at once, and the title screen matches the corners and no longer jumps when it opens.
- Play holds all of Play: one page with your world, your characters and Enter the world across the top, and columns below for you, your home, quests and the fleet, and crafting, as many side by side as your screen fits.
- The Ship status page is part of Your home now: one chart shows where the power comes from (the home, the ship, the battery) and where it goes, and power, water and air each draw a graph over time, ten minutes to a day.
- Air no longer reads 0% before you enter the world.
- The ship's power is counted once: the ship's feed is your home's one supply, and it charges your home's battery too.
- If the ship ever fails to load, the game says so on screen: which file, which line, what was wrong, and that an update will fix a file newer than the app.
- Scroll to the top of a chat room to read back to its very first post.
- A chat room carried by two servers keeps working when one of them is down.
- Every colony ship is plated, its glass roof stands on ribs, gutters and columns at their real sizes, and seen from far away it stays drawn as it stands.

### v0.1595.0 (21 December 2026)

- A chat room shared by two servers is one list in time order, and it holds every linked server's posts, the update posts included.
- The game's corner is called Game and opens the worlds you can play in. Avatar holds you, your quests and the fleet; Home keeps your things: storage, the garden, mining and vehicles.
- The website now looks like the app: its corners, chat, widgets, Settings and Menu pages use the app's own theme and rows.
- The Library opens on HumanityOS on One Page in both apps, and pages no longer flash key names before their words load.
- The ship holds still under a still camera, every homestead garden on the ring is planted from its plan, and a new home's car parks at its kerb.
- Find and Directions work aboard the mothership, in both apps.
- Agartha, the story's planet, is built at its decided size: 4 Earth widths at 1.5 g, with a desert.
- Settings' attack test pulse works, and an attack seen while a page is open glows the screen's edges.

### v0.1596.0 (22 December 2026)

- HumanityOS speaks Simplified Chinese in both apps: the chat, Settings, the tools, the safety screens, and every item, recipe, plant, creature and quest in the game. An AI translated it and other AI readers checked it; where the two disagree, the English counts.
- With the four corners (the website's own bar on a computer, and a choice under Theme, Menu and corners, in the desktop app), every page is a button in its corner, and a corner opens its own page: Life opens Profile, System opens Settings, Play opens Avatar and Society opens Humanity. Pages that belong together share a button, 27 instead of 45.
- Nearly every page of the website now looks like the desktop app, and its Download page starts with your own device.
- The ship runs much faster on foot: looking up from the grass, a frame took 11 ms of the graphics card's time where it took 35, measured on one PC.
- Across the ring you see its homes, gardens and streets, with their lamps lit at night, and the trees of every garden down the row stand up to 600 m away.
- The homes have a new roof of glass vaults, and the first ring's front wall is glass with a promenade along it.
- Each ring keeps a real balance of oxygen and carbon dioxide between its plants, soil, people, animals and machines.
- The Map takes you by lift and by stair, and Guide me leads you there with a ring and a thin line on the floor.
- Colony starts with Earth and the mothership, and shows 38 goods with their real prices and yearly production, each read at its source.
- Metal, plastic, rubber, glass and wire are counted by weight, and every recipe takes in at least what it makes.
- The words about canning, dried beans, cassava, rehydration salts and wounds were checked against official sources and corrected.
- Voice rooms follow their channel's reading rule.

### v0.1597.0 (22 December 2026)

- Mining is real: drones bring home rock, the refinery takes it apart, and 3D printers in the home turn the metal, plastic, glass and ceramic into 128 tools, pots, knives, buckets and parts. Everything adds up by weight.
- Any machine takes a list and works through it, also while you are away. A mining tug brings about 8 tonnes a trip, and the ship's dock prints whole vehicles.
- A town centre on Main Street with a town hall and a square, the first covered walk of shops, and two more gardens for homes.
- House fronts and garden walls are lit by day, where they were black at noon under the roof.
- Colony shows the air of your home's ring, and your garden breathes the same air.
- The first alien attacker can be tried from the Cheats page: it runs in and bites, and a shut door keeps it out. Nothing attacks by itself yet.
- The website's Wallet shows a Solana balance, history and tokens again. Sending is off until a server's owner turns it on, and trading is gone from the page, with the reason written there.
- The website's menu, the Library's documents and the first run speak Simplified Chinese too.
- Every poison in the chemistry tables says to get medical help at once, checked against official sources.
- Protect Key on the website leaves no readable copy of your key in the browser.

### v0.1598.0 (23 December 2026)

- The first attack on the ship, after ten hours of play in your own world: ten minutes of warning, a drill first, and nobody has to fight. Bracing the door or treating the hurt pays the same.
- A hole in the ship costs the ring its air until it is patched, and every home has a refuge at the foot of its lift with air for two people for over a week. Nothing makes a hole by itself yet.
- Five houses to live in, with the roof, walls, fence and paint yours to pick. Homes stand all the way round the ring, with real greenhouses.
- 32 machines and fittings are real models, and the furniture is oak made for this game.
- Campfires, welding, engines and more have flames, smoke, sparks and light, and a pair of teleporters is a portal you walk through. The effects never flash more than three times in a second.
- Almost everything in the game can be made at home; what no home makes says why.
- The ship runs on 70 reactors, one for every 500 homes.
- Each corner's pages stand as icons down the side of the window, and the language has its own button.
- A call survives a short loss of the network, and even a restart of the server.
- A name can be written in any alphabet, one alphabet a name, and cannot pass for somebody else's. Arabic and Hebrew messages read from the right.
- Whoever types that someone is in danger finds help first, in English and in Chinese. The first aid, mental health and other safety guides can be read in Simplified Chinese.
- Shaostoul's promise stands on the Mission page.

### v0.1599.0 (24 December 2026)

- Light belongs to the place it is in: the ring is lit by its own light, lamps near you stop at walls, daylight fills a room through its windows, and your eyes get used to the dark.
- The sea has no gaps, and you can look into the water near the shore.
- Stones, bark and bricks stand out, feet leave prints in snow and mud, storms have lightning, and there is a photo mode.
- The first tram runs under Main Street, and the two Commons are whole places with kitchens, gardens and orchards.
- The Theme page holds everything about how HumanityOS looks, all 122 icons included, and a look can be shared as a file.
- Nobody can take your things, in any mode. A world is Peaceful unless its owner chooses Combat, and attacks can reach everybody on a server.
- No film or live stream flashes more than about once in a second, in the app and on the website.
- A new version is tried once before it goes in, and after two crashes in a row you can go back to the one before.
- The Wallet can check any Solana coin: who can change it, read from the blockchain. Facts, no score and no advice.
- A server's owner can show what the server costs and what comes in, in figures only the owner enters and signs. Every server has it at /money.
- A HumanityOS started from the icon by the clock, or by Windows, finds all its files again.

### v0.1600.0 (24 December 2026)

- The ring's floor goes all the way round: the streets curve up and on, with homes on both sides, and 112 of them can be lived in.
- Street lamps after dark, lit windows far away, and a spine and a mast on the ship.
- A full server keeps a line: your place in it, how long it may take, and two minutes to step in when it is your turn.
- Each player needs about a seventh of the internet they did in a crowd of 200, and people far away still move smoothly.
- What is built on a server stays through a restart, and a home belongs to its owner's key.
- Room messages are kept for one year unless a server's owner chooses otherwise.

### Outreach

- HumanityOS is listed on AlternativeTo (approved 18 November 2026), next to Discord, Element, Signal, Telegram and other chat apps: https://alternativeto.net/software/humanityos/about/
- The project now says who holds the copyright: Shaostoul and the HumanityOS contributors, each keeping what they wrote, so nobody can take it private.
- A code of conduct covers the project's GitHub and Discord with the same rules as united-humanity.us, and says how to report harassment and appeal a decision.

### After v0.1601.0 (29 December 2026, in the next release)

- While the 3D world gets ready, its progress sits in the green corner at the bottom left, so every page stays free to use.
- Footsteps and doors are soft, and doors far away are quiet.
- Edit look has two tabs, Appearance and Wardrobe, and every number can be typed: a height as 1.72 m, 172 cm or 5'8.
- Edit look fits half a screen: one tidy column, clear section names, and Done always in reach.
- The numbers on the ship's petals turn with their petals.
- People stand straighter: they lean half as far onto one leg.
- A mirror hangs by the map in the town square: press E to change how you look, as a guest of a server too.
- None in the wardrobe really takes a piece off, down to the space suit.
- The middle of the ship is open from ring to ring.
- The Donate page says what giving is for, puts the ways to give side by side, and shows six ways to help without money.
- The Donate page says what HumanityOS costs each month, in steps whose every figure you can open and check, and has a wishlist.
- The Donate page shows what a server costs in nine parts of the world, and how many people it holds.
- The crypto wallet is gone from HumanityOS. If you ever put coins in it, they are still yours: [a small script in our repository](https://github.com/Shaostoul/Humanity/blob/main/scripts/wallet-key-out.js) gives you the wallet's key on your own computer, without internet, to bring into another Solana wallet ([how](https://github.com/Shaostoul/Humanity/blob/main/docs/design/wallet.md)). Nobody from HumanityOS ever asks for your 24 words, and no website needs them for this. "Check a coin" stays, on the Donate page.
