# Privacy: what this server keeps about you

*Last changed 2 January 2027. This page covers the server at united-humanity.us, its website, and
what the HumanityOS app sends.*

HumanityOS is free, open-source software. There are no ads, nothing is sold, nobody is paid for your
data, and there are no analytics or tracking scripts.

## The short version

- **You do not sign up.** Your identity is a key, a long secret number made on your own device from
  your recovery phrase. We never ask for your name, email, phone number, birth date or a password.
- **The server keeps what you publish** so that others can see it: your chosen name, your profile
  and files you share **until you erase them**, and messages in rooms **for one year**, or until you
  delete them. Pinned messages, and everything in #announcements, stay until someone deletes them.
- **Private messages are sealed:** locked on your device so that only the person you write to can
  open them. The server holds each one for 30 days, even after it is delivered, and cannot open it.
- **Like every website, the server sees your internet address** (IP address) when you visit. The
  web server writes it in its logs, which are deleted after about 3 days.
- **No cookies.** The website sets none.
- **You can download what the server holds about you, and erase your account yourself**, at any
  time, without asking anyone.

## This server, and other servers

This page is about the server at **united-humanity.us**. The project's maintainer runs it, who goes by
**Shaostoul**: one private person in Washington State, USA, not a company. The top of this page at [united-humanity.us/privacy](https://united-humanity.us/privacy)
shows who is responsible and the address to write to.

Anyone can run a HumanityOS server of their own, and each owner decides for that server. At the top
of its own privacy page (`/privacy`), every server shows what its owner has published: who is
responsible, one address for privacy questions and legal notices, the country its computer is in,
and the privacy authorities people there can complain to, with how long that server keeps each thing
below. A server whose owner has not filled this in says so.

## What is kept, why, who can see it, and for how long

"The admins" are the maintainer and the people the maintainer chose to help run the server. Whatever
is not sealed, the maintainer could also read on the server itself, and uses that only to run the
server and keep it safe.

### What you share

| What | Why | Who can see it | How long |
|---|---|---|---|
| **Your account**: your public key, chosen name, role, when you joined and when you were last here | So people know who wrote what, and so the server knows what your role allows | Members of this server. Everyone sees your name beside what you post in open rooms. The public member list names you only if you choose to be listed. With "Show others when I am online" off, others see you as offline | Until you erase your account |
| **Your profile**: only what you fill in | So others can get to know you | Everyone, except what you mark for friends only | Until you change it or erase your account |
| **Messages in rooms**, and reactions | So the people in the room can read them | Rooms open to anyone: everyone, also without an account. Members-only rooms: the members | One year, then they delete themselves; sooner if you delete them. Pinned messages, and everything in #announcements, stay until someone deletes them |
| **Private messages** | To bring them to the other person, and to each of that person's devices. The server cannot tell whether every device has a message yet, so it does not delete it at the first delivery | Only the two of you: it is sealed. The server sees who it is for and the day it arrived, and does not keep who sent it | 30 days from the day it arrived. You can empty your own mailbox sooner, see "What you can do" |
| **Private groups**: the group's name, who is in it, when each message was posted, and the sealed messages | To bring messages to the group | What is said: the group's members. The rest: the members, and the servers that carry the group | Until you erase your account; a group you started closes then |
| **Files you upload** | To share them | The people who can see the place you put them. Files in private messages are sealed, so only the two of you | Until you delete them; from chat, the oldest go once you have more than your role may keep; files in private messages 30 days; a file you started on the Files page and never published 1 day |
| **What you put on the shared pages**: tasks, comments, projects, marketplace listings and reviews (a listing can name a place and ways to pay), skills, streams | So others can answer, help or trade | Mostly everyone. The page you post on is where it shows | Until you delete it or erase your account; somebody else's finished trade or project stays, without your key |
| **Votes and proposals** | To count them, and so that anyone can check the count | Everyone | While a vote is open: until you erase your account. Once it has closed, your vote stays, and so do proposals you made |
| **Your progress in the shared game world**: your home's plot, what you built, your quests and things | So the world remembers it | Other players see your character and what you built. You decide who sees your name there | Until you erase your account |

**Hidden details in pictures and videos** (where and when one was taken, the camera, its colour
profile, anything added after it) are removed on your device and again on the server, which keeps only
what is needed to show or play it. A picture sent in chat goes at phone size, made new from its
pixels, unless you choose to send the original. If a file's details cannot be removed, the app asks
before sending it as it is.

**Voice and video calls** are not recorded. They pass through this server sealed, so the people you
talk to see this server's address and not yours. If you choose a direct connection in the settings,
they do see your address.

### What is kept for you alone

| What | Why | Who can see it | How long |
|---|---|---|---|
| **Your settings sync**: notes, to-dos, garden, settings | So they follow you to a new device | Only you: sealed with a key from your recovery phrase | Until you erase your account |
| **Your block list**: whom you have blocked | So that all your devices, a new one included, block the same people | Only you: sealed. The server can see that you have a list, when it changes and roughly how long it is, not who is on it | Until you erase your account |
| **A backup of your vault**, if you make one | So you can get it back on another device | Only you: sealed | Until you erase your account |
| **Your computer's parts** (system, processor, graphics card, memory), only if you press Save | So the app can remember them for you | You. It is not sealed | Until you delete it |
| **Notifications** you turned on: the address your browser gives for them | To send you a notification | Nobody but the server uses it | Until you turn them off, or your browser drops them |

### What keeps the server safe and working

| What | Why | Who can see it | How long |
|---|---|---|---|
| **The web server's log** of each visit: your IP address, the time, the address you asked for, the page that sent you, and your browser's name | To keep the site working and to stop attacks and abuse | The maintainer | About 3 days |
| **The block list's log**: IP addresses that sent far too many requests | To stop attacks | The maintainer | About 5 weeks; a block itself lasts 1 hour or 1 day |
| **The chat server's log**: what happened and when (someone signed in, a limit refused someone), never who. It holds no key, name or IP address. When a limit refuses many attempts from one place, it writes a short code for that place that changes every day and cannot be turned back into the address. One exception: if your game app makes a move nobody could make, the line names the start of your key | To find and fix faults and abuse | The maintainer | 14 days |
| **Reports** you make or that name you | So moderators can act on them | The admins and moderators | 90 days after a decision |
| **Copyright claims**: the name and contact of the person who claims | To answer the claim, as the law asks | The admins | 90 days after a decision |
| **Bans and mutes**: key, name and reason | So that they hold | The admins | Kept, even after an erase |
| **Bug reports** you send: what you write, and with it your name and key, your browser's name and window size, and the page you were on | To fix the problem | What you write: everyone. Who sent it and from where: the admins and moderators | Kept; when you erase your account, without your name, key, browser or page |
| **Backups** of the server's database | To recover from a failure | The maintainer, who holds the key: they are sealed | Each copy between about 7 hours and about 15 days; a copy an admin makes by hand, until it is deleted |

The server does **not** keep your IP address in its database, a list of who follows whom, a record
of which pages you read, or anything about you from other websites.

### What stays on your own device

- **Your recovery phrase and your keys.** The server never gets them. In the browser they are locked
  only once you set a passphrase, so set one if others use that browser.
- **Your copies of your private messages**, and the desktop app's calendar and saved games.
- **Health, body measurements, diet and fitness details.** The desktop app keeps them in a file on
  your computer, sealed with a key from your recovery phrase. The website keeps its private profile in
  your browser, not sealed there, so anyone using that browser can see it. Please do not post health
  details in public rooms.

## Where it is kept

- **The server** is a rented computer in the United States. If you use it from another country, what
  you send goes there.
- **The backups** are in three places, all sealed: on the server, on the linked server public.guide,
  which cannot open them, and on the maintainer's own computer. Uploaded files are not in them.

## Who else sees something

- **Linked servers.** HumanityOS servers can link up and share rooms. One server is linked to this
  one today: public.guide, run by the same maintainer. It gets copies of the public parts (messages in
  shared rooms, public profiles, bans, and the public keys people seal messages to) and keeps our
  sealed backups.
- **Other companies, only for these things.** Each sees your IP address when your device asks it:

| Who | When | Why |
|---|---|---|
| **GitHub** | When you press a download button; and the desktop app asks it about once an hour whether there is a new version (Settings, Updates lets you change that) | The app's files are published there |
| **Your browser's maker** (Google, Mozilla or Apple) | When you turned notifications on and one is sent | It carries them, sealed: it sees when one arrives, not what it says |
| **Google or Cloudflare** | Only if you pick that way of connecting calls in the settings | To help two devices find each other |
| **NASA, or a game shop** | Only if you turn on live weather or game covers in the desktop app | The weather and the pictures come from there |
| **Another website** | When you open its link, or press to load the picture beside a link | You asked for something that is there |

- **Not Solana.** When you check a coin on the Donate page, this server asks a Solana server about it. Solana sees this
  server's address and not yours, and this server keeps no record of what was asked.
- **The Android app**, if you turn on "Stay connected while HumanityOS is closed", keeps its own
  connection to this server, so no other company learns that a message arrived.
- **The law.** If the law requires it, the maintainer may have to hand over what the server holds.
  Nobody can hand over what they cannot open: sealed private messages and files.
- **Nobody else.** We do not sell, rent or trade anything about anyone, and we do not share it for
  advertising.

## How it is protected

- **What you seal is locked on your own device** before it is sent, with keys the server never has.
- **Everything travels encrypted** between your device and the server.
- **There are no passwords to steal**, because the server has none.
- **The database is closed** to every other program on the server's computer, and its backups are sealed.
- **Anyone can check this**, because all of the code is public.

## What you can do, and how

- **See what is kept:** press **Export my data**. On the website it is in Chat, with your account
  controls; in the desktop app in Settings, Account. You get a file with everything the server holds
  about you.
- **Change it:** edit your profile, and delete your messages and files, whenever you like.
- **Empty your mailbox early:** in Chat, hold **Delete my server mailbox**. It deletes the private
  messages waiting for you on the server. What is already on your devices stays, so open the app on
  each of your devices first.
- **Erase everything:** press **Erase my account on this server**, in the same place as the export. It
  is permanent, and linked servers are asked to remove your messages and profile.
- **What an erase leaves behind:** bans and reports about you, your votes in decisions that have
  closed and the proposals you made, and bug reports and reports you sent, without your name. Backups
  still hold your data until they run out, as in the table above. For 30 days the server also remembers
  that an account was erased (a scrambled fingerprint, never your key), so that a device of yours that
  was off at the time cannot sign you up again by itself. And the request to the linked servers to take
  you off them, which names your key, waits here for up to 7 days, so that one that was away gets it too.
- **Decide who sees what:** you choose the rooms you post in, what your profile says and which parts
  only friends see, whether you are in the member list, whether others see you online, whether you get
  notifications, and whom you block.
- **Ask, or object:** write to the address at the top of this page, message an admin in the chat (a
  private message is sealed), or open an issue on
  [GitHub](https://github.com/Shaostoul/Humanity/issues) (issues there are public). We aim to answer
  within 30 days.
- **Complain to a regulator:** if you live in the European Union or the United Kingdom you may
  complain to your data protection authority (in the UK, the Information Commissioner's Office).
  On another server, its privacy page names the authorities its owner chose (for a server in the
  Philippines or Singapore, the National Privacy Commission or the Personal Data Protection
  Commission).

Nothing is required of you: you can read the site without giving us anything but what every
website sees, and you choose what to post.

## Decisions made by machine

The server and the web server automatically slow down or block an address that sends too many
requests (for 1 hour or 1 day). Nothing else is decided about you by a machine, and nothing about
you is used to build a profile of your interests.

## Do Not Track

We do not follow you across other websites, so there is nothing for a browser's "Do Not Track"
signal to turn off: every visit is treated the same with or without it. No other party collects
information about you across websites through this site, apart from the services named under "Who
else sees something", which see your IP address when your device contacts them.

## Children

You must be 18 or older to join, and to go into the shared world, where players meet. We chose that
as a precaution while the game is still being made. Reading the website, the tools you use by
yourself and your own world in the game are open to everyone.

Nobody is asked for a date of birth, and we cannot check anyone's age: whoever joins says that they
are old enough. Only that yes is kept, on your own device, and it is not sent to us. If you are a
parent and believe your child has joined, message an admin and we will erase what the server holds
about them.

## What is not right yet

Where the server does something we would rather it did not, this page says so. We found eight faults
on 7 November 2026 while writing it, and fixed seven of them the next day. What is left:

- The server that carries a private group, and the servers it is linked with, can read the group's
  name, who is in it and when each message was posted, though not what was said. Only the group's
  members can ask the server for any of it.

## How this page is kept true

It was checked against the server's code and its settings, not written from memory: all of it on 7
November 2026, and each part that changed since then again, the last on 30 December 2026. When what the server
keeps changes, this page changes with it, its date at the top moves, and the
[devlog](https://united-humanity.us/devlog) says what changed. Every past version is kept in the
project's public history on GitHub.

---

*Laws behind this page, and what they ask: the project's dated research in
`docs/reference/findings/2026-11-07-privacy-notice.md`. The full list of what the server keeps, with
where in the code each part lives: `docs/design/privacy-notice.md`.*
