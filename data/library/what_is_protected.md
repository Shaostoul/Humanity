# What is protected, and what is not

*Checked against the app's code, and the settings of united-humanity.us, on 9
December 2026; what is taken out of photos and videos, again on 23
December 2026; blocking, friends, how long rooms keep messages and the copy of
a home, again on 26 December 2026; who may come into a home in the game, on 31
December 2026. The long version is
[How Your Privacy Is Built](/library#how-your-privacy-is-built).*

This page is for anyone new to HumanityOS. It says, in plain words, what the
app keeps private, what it does not, and what nobody can protect for you. Where
the truth is uncomfortable, it says so.

## What is kept private

- **Your direct messages and group chats are sealed.** Your phone or computer
  locks each one before it leaves, and only the people it is for can open it.
  The server that carries it cannot read it.
- **The server does not write down who sent a direct message.** It keeps two
  sealed copies: one in the mailbox of the person it is for, and one in yours,
  so your other devices can show what you sent. Neither copy says who sent it.
  It keeps them for 30 days unless that server sets another time, read or not,
  and then deletes them. Its backups keep copies longer: on united-humanity.us,
  up to about 15 days more, and a backup an admin makes by hand stays until ten
  newer ones replace it. You can empty your own server mailbox sooner (Delete my
  server mailbox, in the menu of the cog beside your direct messages, a button
  you hold down for 5 seconds); the copy in the other person's
  mailbox stays until its days run out.
- **There is no sign-up.** No email address, no phone number, and no password
  is stored on any server. Your account is a key that lives on your own device.
- **A locked phone keeps your messages to itself.** A notice says who a
  message is from, never what it says (unless you choose that). If your phone
  is set to hide sensitive content on the locked screen, a locked phone with a
  PIN, pattern or password shows only that something new arrived. You can
  turn even that off in Settings, Notifications, and then it shows nothing.
- **Strangers ask first.** Someone who is not your friend cannot send you a
  message. They can only ask to be in contact, and you choose. You can change
  who may reach you in Settings, Safety in the app, or with the Safety button
  under your name in the website's chat. Two people who follow each other are
  friends at once, with nothing to accept.
- **In the game, strangers do not see your name.** Your friends see it over
  your head; to everybody else you are "Somebody". The row "Your name in the
  world", in the same place, lets nobody see it, or anyone.
- **Your home in the game is shut until you open it.** Under Household on the
  Home page you choose who may come in: nobody, friends or everybody. The
  server then keeps a copy of your rooms to show them, without your name, what
  is in your cupboards, or the rooms you keep closed. If only some people may
  come in, the copy is sealed to them and the server cannot read it. It goes
  when you shut your home. If you open it, people will know that the home is
  yours.
- **Whoever you block stays blocked, on all your devices.** You see nothing
  more from them, and they are not told. Every device you use with the same
  recovery phrase blocks them too, also one you set up later. Your servers
  keep the list for that, sealed: they cannot read whom you blocked. (A device
  you added with a link code has a list of its own, so block them there as
  well.) Blocking cannot stop somebody from reading what you post in public.
- **Most photos and videos lose where they were taken.** Before one leaves
  your device, the app takes out the hidden details, such as where and when it
  was taken and the camera. It does this for the usual kinds of photo (JPEG,
  PNG, WebP, GIF, TIFF and DNG, and in the app HEIC and AVIF too) and of video
  (MP4, MOV, 3GP, WebM and MKV). If it cannot read one, it tells you before
  anything is sent. It does not cover everything:
  - A camera's own raw photo (NEF, CR2, ARW and others) cannot be cleaned all
    the way: it needs some of those details to open. The app tells you, and
    asks before it goes.
  - The website cannot clean a HEIC or AVIF photo on your device. Before one
    goes to a room or the Files page it asks you: "Send it anyway, or don't
    send?" If you send it, the server takes the details out when it arrives.
  - What the photo or video itself shows stays: a street sign, a house number,
    a face.
  - Taking the details out is a switch, on at first. If you turn it off, the
    app remembers, and later photos go with their details until you turn it
    back on.
- **A home you show is only a copy.** In the game you can put a copy of your
  home in the #showcase room, for others to walk through. It holds the house,
  its machines and what grows there. It never holds your name, where on the
  ship you live, what you keep or anything you typed, and a room you close is
  shut and empty in it. The card in the room is under your name, like any
  message, and everybody who can open it can walk through the copy, somebody
  you blocked too. While the protected setup is on (Settings, Safety), no copy
  of a home leaves the device.

## What is not private

- **Rooms are not sealed.** The people who run a server can read every
  message in its rooms. A room open to Anyone can be read on the website by
  people who never joined, and its new messages are copied to the servers it
  is linked with. Each room says, above the box you type in, who can read it.
  A server deletes room messages after one year unless its owner chose
  another time, for the whole server or for one room, from a minute to
  forever. The same line above the box says how long. Pinned messages stay,
  and #announcements keeps everything unless the owner changed that. When the
  owner chooses a shorter time, the older messages are deleted at once. But a
  backup made before then still holds them until it is deleted, a linked
  server keeps its copies for as long as it chooses, and anyone who read a
  message may have kept it. Say there only what you would say in a public
  place.
- **The server knows who you are and whose mailbox you write to.** It sees
  who you are each time you sign in, but since 8 December 2026 its log does
  not write down your key or your name (one exception: if your game app
  makes a move nobody could make, the line names the first part of your key).
  On united-humanity.us that log is kept 14 days. For each sealed direct
  message it stores whose mailbox it is for and the day it arrived. It sees
  who sent it at the moment of sending, but does not store that. A server
  that someone changed could keep more, so who runs your server matters as
  much as the app. Every server's privacy page (at /privacy on its website)
  says who runs it, or says plainly that its owner has not said yet.
- **A group shows who is talking, on more than one server.** What is said in a
  group chat is sealed, but the server can see the group's name, who is in
  it, and who wrote when, and it copies all of that, with the sealed messages,
  to every server it is linked with. A group's messages have no end date: a
  server deletes them only when the person who wrote them, or the person who
  started the group, erases their account there.
- **A bug report is seen.** Anyone can read what a bug report says. Who sent
  it, and the page and the browser it came from, only the server's admins and
  moderators can see. A report about the game stopping carries no name at all,
  and the app shows you all of its text before you send it.

## Your recovery phrase is your account

Your 24 words are the way back into your account. Write them on paper and keep
them somewhere safe. Nobody can reset them for you, not even the people who
make HumanityOS.

- **Lose your phone and the paper, and the account is gone**, unless you chose
  trusted people to hold pieces of it (Settings, Account, Recovery through
  trusted people).
- **A lost phone loses old messages.** Your 24 words on another device bring
  back your account and the direct messages the server still holds, 30 days of
  them unless it sets another time. Older ones were kept only on the lost
  phone.
- **Deleting the app's data deletes your key.** Uninstalling the phone app
  does that, and so does clearing a browser's data for the website. Your 24
  words bring it back, or the trusted people you chose.
- **Your 24 words also open your old sealed messages.** Whoever gets them,
  even years later, can open every sealed message for you that a server or a
  backup still holds. The app does not yet change its keys as a conversation
  goes on, which would keep old messages closed; that is planned, not in use.
  Keep the paper as safe as you keep the phone.

## A shared phone is a shared account

Anyone who can open the app on your phone can read your messages and write as
you. Lock your key with a passphrase or a PIN, so the app asks for it when it
opens. A phone locked only by a swipe, with no PIN, pattern or password, shows
every notice whole on its locked screen: that is how Android works.

## What nobody can protect, and why

- **The person you write to.** They can take a picture of the screen, copy your
  message or show it to others. Every message carries your signature, so they
  can prove you wrote it.
- **Your own device.** Anyone holding it unlocked, or harmful software on it,
  can read what you can read.
- **Your network address, from the server you use.** Every server sees the
  address of a device connected to it: that is how the internet works.
  HumanityOS does not put it in its database, but logs keep it. On
  united-humanity.us, the web server's log keeps every visitor's address for
  about three days; an address that asks too often is kept about five weeks by
  the guard that blocks it; and the server's own log, kept 14 days, writes no
  address at all: when it turns away sign-ins for coming too often, it writes
  a short code that changes every day and cannot be turned back into the
  address.
- **What a court orders a server to hand over.** *This is a law.* Each server
  must obey the law where its computer is. A court can order it to hand over
  what it holds: the messages and files in its rooms, its members' names and
  keys, reports and bans, the names and members of groups and who wrote when,
  its logs, and its backups. That includes every sealed message still in its
  mailboxes and groups, read or not, and the senders' own copies. The server
  cannot open the sealed ones, so it cannot hand over what they say.
- **Notices on the website.** *This is a platform holder's rule.* While the
  website is not open, web browsers deliver its notices only through their
  own company's service (Google's for Chrome, Mozilla's for Firefox, Apple's
  for Safari). That company sees which server sent a notice, when it arrives
  and how big it is, never the words. If you would rather it did not, leave
  the website's notices off, or use the app.

## Read more

- [How Your Privacy Is Built](/library#how-your-privacy-is-built): the
  long version, with the reasons behind each choice.
- [Who Can Read Your Messages](/library#who-can-read-your-messages):
  HumanityOS beside 13 other platforms.
- [Unfinished Software](/library#unfinished-software): what can go wrong while
  the app is being built.
- [Your Privacy in Calls and Voice Rooms](https://github.com/Shaostoul/Humanity/blob/main/docs/user/privacy.md): who can see your network
  address in a call.
