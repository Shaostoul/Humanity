# Privacy: what this server keeps about you

*Last changed 26 December 2026. This page covers the server at united-humanity.us and its website.*

HumanityOS is free, open-source software. Anyone can run a server of their own, and each server's
operator decides for that server; this page is about the one at **united-humanity.us**, run by the
project's maintainer, who goes by **Shaostoul**: one private person in Washington State, USA, not a
company. There are no ads, nothing is sold, nobody is paid for your data, and there are no
analytics or tracking scripts.

What you read here was checked against the server's code and its settings on 7 November 2026, and
the fixes since against the code on 8 November, 1 December, 8 December, 24 December and 26 December,
not written from memory.
Where the server does something we would rather it did not, this page says so
(see "What is not right yet").

**Every server says who runs it.** At the top of its own privacy page (`/privacy`), each HumanityOS
server shows what its owner has published: who is responsible for it, one address for privacy
questions and legal notices, the country its computer is in, and the privacy authorities people
there can complain to, with how long that server keeps each thing below. A server whose owner has
not filled this in says so in those words.

## The short version

- **You do not sign up.** Your identity is a key made on your own device from your recovery phrase.
  We never ask for your name, email, phone number, birth date or a password.
- **The server keeps what you publish** so that others can see it: your chosen name, your profile
  and files you share **until you erase them**, messages in rooms **for one year**, or until you
  delete them. Pinned messages, and everything in #announcements, stay until someone deletes them.
- **Private messages are sealed** on your device before they leave it. The server holds them for at
  most 30 days and cannot open them.
- **Like every website, the server sees your internet address** (IP address) when you visit. The
  web server writes it in its logs, which are deleted after about 3 days.
- **No cookies.** The website sets none.
- **You can download what the server holds about you, and erase your account yourself**, at any
  time, without asking anyone.

## What is kept, why, and for how long

| What | Why | How long |
|---|---|---|
| **The web server's log** of each visit: your IP address, the time, the address you asked for, the page that sent you, and your browser's name | To keep the site working and to block attacks and abuse | Deleted after about 3 days |
| **The block list's log**: the addresses blocked for too many requests | To stop attacks | About 5 weeks; a block itself lasts 1 hour or 1 day |
| **The chat server's log**: what happened and when (someone signed in, a limit refused someone), never who: since 8 December 2026 it writes no key, name or IP address. When a limit refuses many attempts from one place, it writes a short code for that address that changes every day and cannot be turned back into it. One exception: if your game app makes a move nobody could make, the line names the start of your key | To find and fix faults and abuse | 14 days; lines from before 8 December 2026, which name keys and names, are gone by 23 December 2026 |
| **Your key and chosen name, your role, when you joined** | So people know who wrote what, and so the server knows your role | Until you erase your account |
| **Your profile** (what you choose to fill in) | So others can see it; fields you mark for friends only are kept back from everyone else | Until you change it or erase your account |
| **Messages in rooms**, reactions | So the room can read them. Rooms open to anyone are public | One year, then deleted by themselves; sooner if you delete them or erase your account. Pinned messages, and everything in #announcements, stay until someone deletes them |
| **Private messages** | To deliver them when the other person comes online | Sealed; deleted after 30 days |
| **Files you upload** | To share them. A picture's or a video's hidden details (where and when it was taken or filmed, the camera, its colour profile, anything added after it) are removed on your device and again on the server, keeping only what is needed to show or play it; a picture sent in chat goes at phone size, made new from its pixels, unless you choose to send the original. If a file's details cannot be removed, the app asks before sending it as it is | Until you delete them or erase your account; files sent in private messages, 30 days |
| **Your settings sync** (notes, to-dos, garden, settings, sealed with a key from your recovery phrase) | So your settings follow you | Until you erase your account |
| **Your block list**: whom you have blocked, sealed with a key from your recovery phrase. The server can see that you have one, when it changes and roughly how long it is, not who is on it | So that all your devices, a new one included, block the same people | Until you erase your account |
| **Notifications** you turned on: your browser's push address | To send you a notification | Until you turn them off or your browser drops them |
| **Reports** you make or that name you | So moderators can act on them | 90 days after a decision |
| **Bans** | So a ban holds | Kept, even after an erase |
| **Bug reports** you send: what you write, and with it your name and key, your browser's name and window size, and the page you were on | To fix the problem. Everyone can read what you write; who sent it and from where only the admins and moderators see | Kept; when you erase your account, kept for the admins without your name, key or browser |
| **Your progress in the shared game world** | So the world remembers what you built | Until you erase your account |
| **Backups** of the server's database (sealed) | To recover from a failure | Each copy for between about 7 hours and about 15 days; a copy an admin makes by hand, until it is deleted |

The server does **not** keep your IP address in its database, a list of who follows whom, a record
of which pages you read, or anything about you from other websites.

### Things we never ask for, and do not want

Health, body measurements, diet and fitness details stay on your own device: the desktop app keeps
them in a file on your computer, sealed with a key from your recovery phrase, and the website keeps
its private profile in your browser (not sealed there, so anyone using that browser can see it).
None of it is sent to the server. Please do not post health details in public rooms.

## Who can see it

- **Everyone:** what you publish in public: your chosen name, your profile (except friends-only
  fields), messages in rooms open to anyone, files you share publicly, and your public key.
- **Members of this server:** what is posted in members-only rooms.
- **The operator and the admins:** what the server holds, except what is sealed (private messages,
  private files, your settings sync, your block list, your vault backup). They use it only to run the server and
  keep it safe.
- **Linked servers:** HumanityOS servers can link up and share rooms. A server linked to this one
  (on 7 November 2026, public.guide, run by the same maintainer) gets copies of the public parts:
  messages in shared rooms, public profiles, key cards, bans, and our sealed backups. When you erase
  your account, linked servers are asked to remove your messages and profile.
- **Services your browser contacts for some pages:** the wallet asks CoinGecko for the price of
  SOL; the download buttons fetch the app from GitHub, only when you press one.
  Each of them sees your IP address when your browser asks. The wallet's other questions, such as your
  balance, go to this server, which asks a Solana server: Solana sees this server's address and not
  yours, and this server keeps no record of what was asked. Emoji pictures come from this server
  itself, so no other service sees you load them. If you turn on notifications, your browser's
  maker (Google, Mozilla or Apple) carries them sealed: it sees when one arrives, not what it says.
  The Android app, if you turn on "Stay connected while HumanityOS is closed", keeps its own
  connection to this server instead, so no other company learns that a message arrived.
- **Nobody else.** We do not sell, rent or trade anything about anyone, and we do not share it for
  advertising.

If the law requires it, the operator may have to hand over what the server holds. He cannot hand
over what he cannot read: sealed private messages and files.

## Your choices

- **See what is kept:** "Export my data" downloads everything the server holds about you as a file
  (website: Chat, then your account controls; desktop app: Settings, Account).
- **Change it:** edit your profile and delete your messages and files at any time.
- **Erase it:** "Erase account" removes your account and its data from this server, and asks
  linked servers to remove your messages and profile. It is permanent. The server remembers for 30
  days that an account was erased (a scrambled fingerprint, never your key), so a device of yours that was
  offline at the time cannot sign you up again by itself. Some things stay, and the erase dialog
  names them: bans and reports about you; your votes on decisions that have already closed, and the
  proposals you made; bug reports and reports you sent, without your name. A group you started is
  closed. Backups age out as described above.
- **Object, or ask a question:** message an admin in the chat (a private message is sealed end to
  end), or open an issue on [GitHub](https://github.com/Shaostoul/Humanity/issues) (issues there are
  public). We aim to answer within 30 days.
- **Complain to a regulator:** if you live in the European Union or the United Kingdom you may
  complain to your data protection authority (in the UK, the Information Commissioner's Office).
  On another server, its privacy page names the authorities its owner chose (for a server in the
  Philippines or Singapore, the National Privacy Commission or the Personal Data Protection
  Commission).

Nothing is required of you: you can read the site without giving us anything but what every
website sees, and you choose what to post.

Your choices in the app, once more in brief: rooms you post in, a profile you fill in or leave
empty, friends-only fields, notifications on or off, "Show others when I am online", and blocking anyone.

## Decisions made by machine

The server and the web server automatically slow down or block an address that sends too many
requests (for 1 hour or 1 day). Nothing else is decided about you by a machine, and nothing about
you is used to build a profile of your interests.

## Do Not Track

We do not follow you across other websites, so there is nothing for a browser's "Do Not Track"
signal to turn off: every visit is treated the same with or without it. No other party collects
information about you across websites through this site, apart from the services named under "Who
can see it", which see your IP address when your browser contacts them.

## Children

HumanityOS is for a general audience and is not meant for children under 13. If you are a parent
and believe your child has used it, message an admin and we will erase what the server holds about
them.

## Where it is

The server is in the United States. If you use it from another country, what you send it goes
there.

## What is not right yet

We found eight faults on 7 November 2026 while writing this page, and fixed seven of them by 8
November (who is online, erasing an account, bug reports, the website asking GitHub, files in
members-only rooms, the settings sync, and who could read a group's details). What is left:

- The server that carries a group, and the servers it is linked with, can read the group's name, who
  is in it and when each message was posted, though not what was said. Only the group's members
  can ask the server for any of it.

## Changes to this page

When what the server keeps changes, this page changes with it, its date at the top moves, and the
[devlog](https://united-humanity.us/devlog) says what changed. Every past version is kept in the
project's public history on GitHub.

---

*Laws behind this page, and what they ask: the project's dated research in
`docs/reference/findings/2026-11-07-privacy-notice.md`. The full list of what the server keeps, with
where in the code each part lives: `docs/design/privacy-notice.md`.*
