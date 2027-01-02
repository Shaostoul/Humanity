# Blocking, safety settings, reports and who can see your address

**Status (2026-12-22):** built in both apps: blocking, who can reach me and contact requests,
friendship passes that can be taken back, reports the admins can check, warnings and the
recovery-phrase guard, the protected setup, calls that go through the server, encrypted files in
private conversations, and an admin's erase. Section 9 lists what is not built.

**Code.** The relay: `src/relay/handlers/reach.rs` (who gets through), `friend_passes.rs`,
`dm_answer.rs`, `reports.rs`, `account_erase.rs` (all in `src/relay/handlers/`),
`src/relay/storage/friend_passes.rs`, `src/relay/storage/reports.rs`, and the call forwarder
(`src/relay/call_forwarder.rs`, `call_credentials.rs`, `call_stream.rs`, `stun_wire.rs`). Shared by
all: the pass itself, `crates/humanity-protocol/src/pq_crypto.rs`. The desktop app: `src/engine/`
(`reach.rs`, `block.rs`, `choice.rs`, `put_answer.rs`, `protected.rs`, `group_report.rs`,
`household.rs`), `src/net/` (`reach.rs`, `block_list.rs`, `choice.rs`, `warnings.rs`,
`protected.rs`, `protected_store.rs`, `call_connection.rs`), and the page `src/gui/pages/safety.rs`.
The website: `web/shared/` (`reach.js`, `friend-pass.js`, `block.js`, `report.js`,
`group-report.js`, `warnings.js`, `protected.js`, `call-connection.js`) and
`web/chat/chat-privacy.js`, which draws Settings > Safety. **Data:** `data/safety/`
(`report_reasons.json`, `outside_help.json`, `warnings.json`), `data/gui/safety_presets.json`,
`data/net/call_connection.json`.

**Its neighbours:** a person's settings for one other person
([per-person-controls.md](per-person-controls.md)), direct messages
([direct-messages.md](direct-messages.md)) and the key cards they are sealed to
([key-cards.md](key-cards.md)), calls and the forwarder in full
([calls-and-voice-rooms.md](calls-and-voice-rooms.md)), files people send
([files-showcase.md](files-showcase.md)), what is shown, hidden and kept as evidence
([hide-and-keep.md](hide-and-keep.md)), [notifications.md](notifications.md), and the exact bytes
of every signature ([cryptography.md](../reference/cryptography.md)).

**The record:** the survey of 2026-10-09 that started this, the choices weighed and not taken, the
first plan and its questions, each step's list of proofs, and how the rules in 10l to 10o were
found are word for word in [the build record](../history/2026-10-blocking-and-safe-mode.md), under
the section numbers used here.

**Checked against the code 2026-12-22**, when this document was split from its record. Corrected:

- the friendship pass is version 3, bound to the server's address (5, 10b);
- there are four kinds of contact, voice messages being the fourth (6.2, 10c);
- the narrow ways past the message setting are listed in one place: contact requests, group
  reports, gifts, file passes and an organisation's door (3.3);
- a household permit can be taken back since 2026-10-12, and Block takes it back (5.6);
- the per-person choices live in the relay's own table `reach_settings`, not in columns (10c);
- the list of members in the chat no longer carries the keys messages are sealed to (6.2);
- a ring to someone who is not connected and does not hide it is answered `offline` (4.5);
- a report can also be about a file on the Media page, and a report about an admin or moderator is
  never shown to that person (10e);
- the call port is open on both live servers, and calls can go over a web connection where a
  network blocks UDP (7.4, 10f);
- the protected setup's words are the file's, and its state has its own file (10h);
- parts of the plan that were never built are now listed as such, in section 9.

The operator's request, 2026-10-09, verbatim:

> "We need to give users the tools to protect themselves. We should also
> probably add a kid safe mode that protects kids from online predators and
> scams. I guess kind of for everyone since no one wants to be
> scammed/harassed/abused."

---

## 0. In plain words: what protects a person

Each line is a rule the code must keep. The section named holds the detail.

**Who gets to you**

- You decide who can reach you, separately for messages, voice messages, calls and things held out to you in the game.
  From the first minute: messages, voice messages and gifts from friends, calls only from people
  you choose. The server enforces it, for its own admins and moderators too. (10c)
- In the game your name is for your friends until you choose otherwise. To anyone else you are "Somebody", and the server
  does not send them your name at all. ([names-in-the-world.md](names-in-the-world.md))
- You choose which friends count, one tick each for Message, Call and Give. (10c-ii)
- Under those settings a stranger has one way to you: a contact request that shows you their name
  and nothing else, five a day for each sender. You accept or ignore it, and ignoring tells no one.
  "Nobody" stops contact requests as well. (10c)
- A friendship lasts until one of you ends it, and ending it works at once. (5, 10a)
- Nobody can put you in a group. You are a member only by your own signed join. (3.7, item 4)
- People are not told whether you are online unless you choose to show it, and calling you is not a
  way to find out. You are in the member directory only if you choose to be. (3.5)

**Blocking**

- You can block anyone in one press, with no question asked, and undo it. (10d)
- From then on you see and hear nothing from them: no messages, contact requests, posts, replies,
  reactions, typing, group messages or calls, and in the game their figure and name
  are not drawn for you. (4.5)
- They are never told. (4.7)
- A block follows you to every server and every device you use, and no server learns whom you
  blocked. (4.2, 10d)
- No server keeps a list of who your friends are, whom you follow or whom you blocked. (4.2, 5.3)

**What arrives**

- Nothing in a private conversation can be read by the server, files included. (10k)
- Known tricks (asking for money, for your recovery phrase, to move elsewhere, to hurry or keep a
  secret) are pointed out under the message, by a check that runs only on your device. (10g)
- A link from someone who is not a friend opens only when you choose, their pictures load only
  after a click, and a picture on any other website never loads by itself. (7.4, 10g)
- Your own app never lets your recovery phrase leave in anything you write. There is no way to send
  it anyway. (10g)

**Your address**

- In calls and voice rooms the others see the server's address, never yours, unless you choose a
  direct connection for yourself. No company's server is asked for your address unless you choose
  that too. (10f, 10p)
- Nobody can learn your address by asking your app for a direct connection. (3.7, item 2)

**When something is wrong**

- You can report a person, a message, a post, a file or a group message, and choose exactly what to
  hand over. What you attach from a direct message carries the sender's own signature, so an admin
  can check it. (10e)
- The person you report is never told who did it. A moderator who is reported never sees the report
  or decides it. (10e)
- A report about a group can go to the group's creator, the one person who can check it and remove
  someone. (10j)
- When someone may be in danger, the report shows the emergency number and the reporting line for
  your country. The app never looks up where you are. (10e-ii)
- You can erase what a server keeps about you, and an admin can do it for someone who cannot. (10i)

**For someone you look after**

- The protected setup locks the narrow settings with a PIN on that device. Anything that lets fewer
  people in (block, report, unfollow, leave, mute) is never locked. (10h)
- It never checks anyone's age, never asks the computer or phone for one, and no server is told the
  device is protected. Nothing on screen says it makes anything safe. (6.1, 10h)

**On all your devices**

- A choice you take back on one device stays taken back on the others. No device of yours gives a
  permission back because it missed the change. (10m, 10n, 10o)

---

## 1. Words used here

- **Relay (the server).** The HumanityOS server program. It passes messages between people and
  stores what it must. Anyone can run one.
- **Identity key.** Your identity is a public key, a long string of hex digits, made from your
  recovery phrase on your own device. There is no sign-up: no email, phone number or password held
  by a company. Display names are labels on top of the key and can change; the key cannot.
- **Direct message (DM).** A private message to one person. Since 2026-08-23 it is **sealed**:
  encrypted for the recipient on the sender's device (the algorithms are in
  [cryptography.md](../reference/cryptography.md)), so the relay cannot read it, and the sender's
  identity travels **inside** the sealed part, signed. This is called **sealed sender**.
- **Mailbox.** Where the relay keeps sealed DMs until the recipient fetches them. It stores the
  recipient's key and the sealed blob, and no sender.
- **Following / friends.** You follow someone; when two people follow each other they are friends.
- **Friendship pass** (older text says friendship certificate, or "cert"). A short note, signed by
  you, saying "this person may contact me, in these ways". Your app gives it to your friend; their
  app shows it to the relay with each message or call to you, or thing held out to you. The relay checks the
  signature and stores nothing. This "client holds it, relay checks it without remembering it"
  approach is the house pattern for anything that would otherwise need a list of who knows whom on
  the server.
- **Knock.** A DM from someone who holds no pass from you, where your settings let
  strangers in. Each sender gets only a few a day.
- **Contact request.** The one thing a refused stranger can still send: their name, nothing else.
- **Preimage.** The exact text a signature is made over. Both clients and the relay must build it
  byte for byte the same.
- **WebRTC.** The browser standard for calls. It tries to connect two devices directly (peer to
  peer). A **data channel** is a WebRTC connection that carries data instead of sound.
- **IP address (network address).** The number that routes internet traffic to your connection. It
  reveals your internet provider and usually your rough location (city or region).
- **STUN.** A tiny service that tells a device what its public address looks like from outside, so
  WebRTC can try a direct connection.
- **TURN.** A server that forwards a call's packets when a direct connection is impossible, or when
  you do not want the other side to learn your address. Ours is called **the forwarder** here.
- **SFU (selective forwarding unit).** A server that receives each speaker's audio once and sends it
  on to the others in a room. Not built (section 9).

---

## 2. The approach, in a few lines

- **Block** is enforced in two places that keep the promise of no social graph on the server: your
  own app discards everything from a blocked key on every path, and the relay stops honouring the
  pass you gave them, because blocking takes it back. The relay never stores who blocked whom.
- **Friendship passes** carry the server's address, a random serial and what the friend may do.
  Taking one back puts its serial on a list the relay checks. The list names nobody.
- **Who can reach me** is one audience per kind of contact, which the relay checks against the pass
  the sender shows. It keeps no list of friends to do it.
- **Settings for everyone**, safe from the start, plus a **protected setup** locked with a PIN. It
  promises only what software can keep: limits and defaults, never age checks.
- **Reports** carry evidence the admins can check: the DMs you choose to attach still carry the
  sender's own signature.
- **Calls** go through a forwarder built into the relay, so no player sees another's address and no
  other company is asked.

---

## 3. How it works now

### 3.1 How a direct message reaches someone

The path is [direct-messages.md](direct-messages.md). What matters here:

1. The sender's app signs the message inside the seal and sends it (`dm_put`) over its signed-in
   socket, with the pass the recipient gave it when it holds one.
2. The relay refuses anything that is not sealed, refuses bots, and refuses muted members unless they
   write to one of the server's admins or moderators (their way to appeal, BUG-620, 2026-12-22; the
   steps below still hold), then asks who can reach the recipient (10c). A stranger who is let in spends one of their 20 knocks for the day
   (`DM_KNOCKS_PER_DAY`). Sending is paced per sender
   (`src/relay/handlers/dm_rate.rs`), slower for new accounts.
3. The recipient's app opens it, checks the signature inside, drops it if that key is blocked, and
   lists it as a request without its text if the person's own settings would refuse it. So an app
   that skips the server's rule gains nothing.

**Does the relay know who is sending?** At the moment of `dm_put`, yes: the socket proved its key.
It uses the key for the gates and keeps it only in memory (the knock count, the pacing). Knocks are
counted per sender for each UTC day, never per pair, because a per-pair count would be a social
graph again. Neither is written to the mailbox or the database. Every rule in this document is
judged by what the relay must know at `dm_put` and what it must **store**.

### 3.2 Following and passes

Follow and unfollow are sealed control notes (`[[hum:follow]]`, `[[hum:unfollow]]`). When a follow
becomes mutual, each app makes a pass and sends it as `[[hum:friend-cert]]`. The store that holds
follows and passes is **per server** (`DmStore::load`); the block list is not (10d). The desktop app
takes these notes in for every server it is connected to, the ones in the background too; what it owes
there goes out once that server is the open one (`engine/dm.rs` `apply_control`). What a pass
says and how it is taken back: section 5 and 10b.

### 3.3 Every way one person can reach another

| Path | Who gets through | Where | After a block |
|---|---|---|---|
| Direct message | Your Messages setting: friends unless you change it. A stranger you let in has 20 knocks a day | `dm_gate` (`src/relay/handlers/reach.rs`) | The relay refuses it under the safe settings; your app drops it whatever they are |
| Voice message | Your Voice messages setting, checked by the relay from a flag and again by your own app | the same; `file_if_refused_in` (`src/engine/reach.rs`) | As a message |
| Contact request | Anyone, 5 a day for each sender; no one under "Nobody" | the same | Dropped, never listed |
| Follow notice, pass | As a message | `ingest_control` (`src/engine/dm.rs`), `ingestDmControl` (web) | Dropped |
| Friend code | Someone you gave a code: one use, 24 hours | `handle_friend_code_redeem` (`msg_handlers.rs`) | Their hello is ignored |
| Group report to a group's creator | A member of a group you created, 3 a day; no one under "Nobody" | 10j | Dropped |
| A gift | Only to the people `data/contributions.json` names; costs a knock; not under "Nobody" ([contributions.md](contributions.md)) | `gift_receivers` (`reach.rs`) | Dropped |
| Answering a file you offered | Holders of the file pass you gave them, at most 7 days; not under "Nobody" ([files-showcase.md](files-showcase.md)) | `file_pass_of` (`reach.rs`) | Dropped |
| Change notes of an organisation you joined | Members holding the pass you gave when you accepted, until its last day, whatever your Messages setting; your app keeps them as the organisation's records, not as messages | `src/relay/handlers/door.rs` | [organisations.md](organisations.md) |
| Public channel posts, replies, reactions, typing | Everyone who may read the channel ([chat-access.md](chat-access.md)) | the relay's chat path | Hidden by key. The post still exists for others |
| A mention | As a post. The relay also pushes "X mentioned you" to someone offline | `relay.rs`, around `mention_re` | Hidden in the app. The push cannot be filtered per person without telling the server; turn mention notifications off |
| A call | Your Calls setting: people you choose | `call_may_pass` | Never rings; nothing is answered |
| A direct-connection offer | Someone with a pass from you, in a group or voice room with you, or your own devices; and both apps answer only their own devices | `dc_offer_may_pass`; `dc_offer_reason` (desktop), `mayLinkDirectly` (web) | Never answered |
| A voice room | Whoever may read a channel with voice on may join ([chat-access.md](chat-access.md) section 8). Everyone's sound goes through the forwarder | `handle_voice_room` | On the website you can mute them for yourself; on either app, leave, or ask an admin |
| A group (peer-to-peer, signed) | People holding an invite ticket who join themselves; the creator removes members | `src/relay/storage/groups_p2p.rs` | Their messages are hidden for you; leave, or the creator removes them |
| Group invite | A ticket passed by hand or in a DM | 10c | As the message it came in |
| Your profile | Anyone may ask for your public fields; fields you keep for friends need a pass from you | `handle_profile_request` | Friends-only fields close, since the pass is gone |
| Member directory | Only people who chose to be listed | `src/relay/storage/members.rs` | Not per person |
| The list of members in the chat | Every registered name and its identity key, to every connected app; online status is masked for people who hide it | `src/relay/handlers/member_list.rs` | Not per person (section 9) |
| Marketplace contact | A direct message | | As a message |
| Something held out to you in the game | Your Give setting: friends | `reach::allowed` | Nothing comes from them, and what they put down is not there for you (`src/engine/giving.rs`, `over_by_a_block` and `from_blocked`) |
| In the game world | People near you see each other's figure, and the name of whoever shows it to them ([names-in-the-world.md](names-in-the-world.md)). There is no player-to-player chat in the shared world | `src/relay/handlers/game_interest.rs`, `names_shown.rs` | Figure, name and the "here" list are not drawn for you. They still stand there. Somebody without a name is blocked and reported from their card |
| Building near you | Only on their own plot, or yours with a permit from you | `permit_lets_in` (`src/relay/handlers/shared_build.rs`) | Block takes the permit back (5.6) |
| A picture or link in a message | Not contact, but it can show your address: 7.4 | | |

Admins and moderators are bound by every audience above. Once let in, they do not spend knocks.

### 3.5 Privacy settings beside these

- **Privacy tiers** (`data/gui/privacy_tiers.json`; Settings > Privacy in both apps): Private, the
  default, then Balanced and Open. Each presets two switches: showing you online, and the member
  directory.
- **Online status:** hidden by default. The relay then stores no last-seen time and answers a
  hidden person's callers the same way whether they are connected or not (`may_report_offline`).
- **The member directory is opt-in** (BUG-241, 2026-11-03): only a person whose profile says
  `directory:"listed"` is in it.
- **Fields for friends:** pronouns, location and website each have a "friends only" box; location
  starts ticked. Any new privacy key must be merged into the profile's privacy map, never written
  over it (`privacy_with_directory`).

### 3.7 Six defects the survey found, all fixed

Code and tests cite these by number, so the numbers stay. Fixed 2026-10-09 (BUG-170 to BUG-173);
the survey's words are in the record.

1. **The website's data sync answered strangers.** Now it talks only to your own devices
   (`mayLinkDirectly` in `web/chat/chat-p2p.js`).
2. **The desktop app answered anyone's direct-connection offer.** Now `dc_offer_reason` must find a
   reason, and with addresses hidden (10f) only your own devices are answered at all.
3. **Hidden online status leaked through calls and signals (and trade requests, gone since).** Now a hidden person's
   caller gets the same answer either way.
4. **A group's creator could add someone without their consent.** Now an admit counts only beside
   the person's own signed join.
5. **Trade requests were a free letter box** (they are gone since 2026-12-24). Until then
   they obeyed a setting of their own, and a stranger's cost a knock.
6. **The desktop app loaded any website's picture a message named.** Now only pictures from the
   message's own server load by themselves (7.4).

---

## 4. Blocking a person

### 4.1 What a block must stop

When you block someone:

- Their DMs, knocks, follow notices, contact requests and friend-code hellos never show and never
  notify.
- Their public posts, replies, reactions, mentions and typing never show. A reply by someone else
  that quotes them shows that it answers someone you blocked, not their name or words.
- Their calls never ring; their direct-connection offers are never answered. A call you are in with
  them ends, and they are told nothing about why.
- Their group messages are hidden in groups you share.
- In the game, their figure and name are not drawn for you, nor what they put down. Nothing they hold out reaches you.
- The pass you gave them stops working, so they lose the friend's way to you and any friends-only
  profile fields. So does a permit to walk into your home or to build there.
- Your own settings decide whether they can still deliver anything at all (section 4.4).

What a block cannot do, said plainly on screen (section 6.5): it cannot stop them seeing your public
posts or public profile, cannot stop someone making a new key, cannot remove them from a public
channel, voice room or group you do not run, and cannot stop them standing near you in a shared
world.

### 4.2 The hard part

The relay deliberately keeps no list of who knows whom (CLAUDE.md, "The removed tables stay
removed"). A block is a **negative** edge, "A does not want to hear from B", and it is at least as
sensitive as a friendship: a copy of the database, a court order or a careless admin would reveal
that a person blocked their abuser, and an admin could tell the abuser.

So **the server never holds a deny list**, neither plain nor hashed. A plain one can be read by the
operator, in backups and under a court order. A hashed one can still be tested pair by pair by the
running relay, and shows how many people each person blocked. The options as weighed are in the
record (4.3).

### 4.4 Your app, and the pass

Two halves, together:

- **Your app** drops everything whose verified sender is on your block list, on every path, the
  instant you press Block. The list lives on your devices, and sealed on your servers, which cannot
  read it (10d).
- **The relay** stops honouring the pass you gave them, because Block takes it back. With messages,
  calls and gifts at their safe settings, that closes the door on the server too: nothing is
  stored, delivered or pushed. If you have opened a kind to "Anyone", a blocked person's message is
  still discarded by your app.

Because new keys are free, a per-key list on the server would only stop the lazy. "Friends" stops
everyone who is not a current friend, new keys included.

### 4.5 Where each part is enforced

| Path | Your app | The relay |
|---|---|---|
| DM, knock, contact request, follow, pass | Dropped after the signature inside is checked, before it is stored or notified (`screens_dm`; web `isBlockedKey`) | The audience and the withdrawn-pass check at `dm_put` |
| Push to an offline device for a DM | n/a | Sent only for mail that was let in |
| Push for a mention | n/a | Cannot be filtered per person without an edge. "Mentions" can be turned off (`notification_prefs.mentions_enabled`) |
| Posts, replies, reactions, typing | Hidden by key | None (public by nature) |
| Call ring | Ignored silently: no "reject", which would say you are online | The Calls audience at `voice_call`. A refused caller, and anyone who calls a person hiding their status, hears nothing: it rings out. Only a caller who would be let through, ringing someone not connected who does not hide it, is told `offline` (BUG-456) |
| Direct-connection offer | Answered only from your own devices | Refused silently without a pass, a shared group or a shared voice room |
| Group messages | Hidden by author key | None (the creator can remove them) |
| Being added to a group | n/a | An admit needs your own signed join |
| Friends-only profile fields | n/a | A taken-back pass opens nothing |
| Figure and name in the game | Not drawn (`hides_player` in `src/engine/block.rs`), nor in the "here" list | Everybody is sent a code for each player, and whoever may know that player their name, a short id and the first 8 letters of their key too ([names-in-the-world.md](names-in-the-world.md)). When those are the letters of somebody on your list, that person stays undrawn while your app asks for the whole key, which says whether it is them (`src/engine/whose_key.rs`, 2026-12-26). Another player is sent only that and a player's look (`player_told` in `names_shown.rs`) |

The block list is a set of identity keys, never names: names change, and the same name on another
server is another person.

### 4.7 What the blocked person sees

**Nothing that singles out a block.** Under "Anyone" their messages appear sent and are discarded on
your side. Under the narrower settings they get the answer every refused person gets: their app says
the message was not delivered because this person only accepts messages from people they know.
Calls ring out with no answer. Nothing is ever sent to them about it: no notice, no hang-up.

---

## 5. Taking a friendship back

The pass has a serial so one can be withdrawn without touching the others. Its format is in 10b.

**When it is withdrawn:** on Block and on Unfollow (an unfollow means "I no longer consent to the
friend's way in"), and when a tick is taken away (10c-ii). Unfollow tells the other person; a block
sends nothing.

### 5.3 What the relay learns

The relay's list of withdrawn passes, `friend_cert_revocations (issuer_fingerprint, serial,
revoked_day)`, holds random serials under a keyed one-way fingerprint of the key that withdrew them,
never the key: BLAKE3 keyed with the relay's machine-local secret (the erased-accounts one,
`data/erased-accounts.key`, kept beside the live database and never in the backups) over
`hum/withdrawn-pass/v1\n` plus the lower-cased key. Public keys are public, so a plain key or a
plain hash would let whoever holds a copy of the database (a backup, a breach, a court order) see
who took back friendships and when; with the secret outside the database, a copy names nobody. The
different first line means the same key gives unrelated values here and in `erased_accounts`, so the
two tables cannot be matched, and one secret means one file to carry when a server moves.

The rows are **kept when an account is erased**: they name nobody, and deleting them would let
someone who erased and signed up again with the same recovery phrase revive every pass they had
withdrawn. The person's own export lists them by computing their fingerprint. At most 4,096 are kept
for one person (`FRIEND_CERT_WITHDRAWALS_MAX` in `src/relay/storage/friend_passes.rs`); every
withdrawal uses one, permits included. That is a known limit for the long run, and nothing raises it
yet.

If the secret file is damaged (the relay then runs on a secret of its own and says so,
`erase_memory: this_run_only`), the relay fails safe: it records and confirms no withdrawal (the
issuer's client keeps resending) and counts every pass as withdrawn, so friends fall to the
stranger's lane until it is fixed. A lost file is replaced with a new secret, as for erased
accounts, and then the earlier withdrawals stop matching; that is why the file travels with the
database.

A relay modified to log every pass presented at `dm_put` could match a serial to the person who
presented it; that same modified relay could log sender and recipient pairs of every DM today, so
this adds no new class of exposure.

### 5.5 What withdrawing does not do

It does not erase messages they already have, and it does not stop knocks where you let strangers
in. The block in your own app does the second.

### 5.6 Household permits

A permit to walk into your home, or also to build there (`may`, since 2026-12-25), works the same way since
2026-10-12: it carries a serial
(`hum/permit/v4\n{audience}\n{plot}\n{grantee}\n{may}\n{serial}\n{expiry}`), is withdrawn by the same
message and list, and still has an end date, because lending your plot is a temporary thing. The
Household card has Take back. **Block takes back every permit the blocked person holds**
(`enforce_on_store` in `src/engine/block.rs`): someone you let build on your plot who then
harasses you loses that the moment you say so.

---

## 6. Safety settings for everyone, and a protected setup

### 6.1 What software can and cannot promise

There is no sign-up and no age check, and the project will not collect identity documents to add
one. **Nothing in HumanityOS can prove who is a child, or who is an adult pretending to be one.** So
the protection is defaults and limits that hold whoever is on the other end, and a setup a parent
applies on a child's device and locks.

Direct messages and group chats are end-to-end encrypted (a channel is not: the server holds what is
written there). Nobody on the server, including admins, can read them, so every warning in this
section runs **on your own device** and nothing it looks at leaves it. That is a
strength (no one scans your messages) and a limit (the server cannot spot a predator for you).

One rule for the protected setup: **no "this is a child" flag ever leaves the device.** Every switch
it sets is one any adult can set too, so the server cannot single out children's accounts.

### 6.2 The switches

Settings > Safety (native first; web mirrors). The protected setup's values are data:
`data/gui/safety_presets.json`, read by both clients.

| Switch | Everyone, by default | Protected setup | Enforced by |
|---|---|---|---|
| Block a person | Always available | Always available | Client plus relay (section 4) |
| Who can send me messages | Friends; a stranger may send a contact request (a name only) | Friends | Relay (`dm_put`) plus client |
| Who can send me voice messages | Friends | Friends | Relay (a flag on `dm_put`) plus client |
| Who can call me | People I choose (no one until you tick someone) | People I choose | Relay (`voice_call`) plus client |
| Who can hold something out to me in the game | Friends | Friends | Relay (`give`) |
| Who sees my name in the game | Friends | Friends | Relay (`name`) |
| Hide my network address in calls | On ("Private"; you may choose Direct for yourself, 10p) | On, cannot be turned off | Client (relay-only connections) plus the relay's forwarder |
| Warnings on messages (10g) | On, for people who are not friends; asking for money or your recovery phrase also for friends | On for everyone, friends too, with every kind of warning | Client |
| Pictures and files from people who are not friends | A picture loads after a click, a file after Accept | Never shown | Client |
| Listed in the member directory | Off (nobody is listed until they choose it, BUG-241) | Off | Relay |
| Shown as online | Off (Private tier) | Off | Relay |
| Making a friend (follow back, friend code, accepting a request) | Free | Needs the PIN | Client |
| Joining or starting a group, or inviting to one | Free | Needs the PIN | Client |
| Joining a voice room | Free | Needs the PIN | Client |
| Public rooms where anyone posts | Shown | Hidden; showing them needs the PIN | Client |
| Never send my recovery phrase | Always on, no switch | Always on | Client |
| Changing any of the above | Free | Needs the PIN | Client |

**Admins and mods under "Friends":** friends means friends, admins included. A server admin is a
volunteer, not a vetted person, and admins have system notices (`Private` messages) for moderation.
The operator confirmed it (10a, question 5).

**"Hide from the list of members in the chat"** is not offered (section 9). The keys DMs are sealed
to used to travel in that list, which was the reason; they come from each person's own key card now
([key-cards.md](key-cards.md)), so the way is open.

### 6.3 Warnings

`data/safety/warnings.json` holds the patterns, one entry each (infinite-of-x), read by both
clients. Its five entries: asking for money; asking for your recovery phrase, wallet words or keys;
claiming to be staff or a server admin; moving the conversation elsewhere; urgency and secrecy. The
first two apply to friends as well as strangers, because a friend's account can be taken over; the
others to strangers. "Nobody from HumanityOS or any server will ever ask for your recovery phrase."
DMs show the sender's real server role next to their name, so "I am an admin" can be checked at a
glance.

**The outbound recovery-phrase guard:** your own app never lets your recovery phrase leave in
something you write. There is no "send anyway".

Warnings never block a friend's message and never report anything anywhere. How both are matched and
where they show: 10g.

### 6.5 What it says on screen

Per CLAUDE.md "Saying what we will not build, and why", the screens themselves say what the software
cannot do and why, not only the docs. The shipped sentences are in `data/gui/safety_presets.json`
(`sentences`, the setup's reading step) and cover:

- it checks no one's age; it works by limiting who can reach this device (by design);
- messages are encrypted end to end, so nobody, server admins included, can read them to look for
  danger; warnings are checked on this device only, and they miss things (by design);
- anyone can make a new identity for free: blocking stops that identity, and letting only friends
  message you stops everyone who is not a friend (not possible to prevent in software without
  collecting identity);
- the lock protects this app on this device, not another app, another browser or another device;
  the computer's or phone's own family controls can (not possible in software we control);
- public rooms are public: anyone on that server can post there (by design).

### 6.6 The legal questions, answered in dated findings

The feature is never called "kid safe", "child safe" or "compliant with" anything (the full list of
words is in 10h).

- Children's privacy and online safety rules, and whether they reach an app with no sign-up:
  [2026-10-10-childrens-online-safety-rules.md](../reference/findings/2026-10-10-childrens-online-safety-rules.md).
- What a server operator must do on learning of child sexual abuse material:
  [2026-10-10-report-duties-child-abuse-material.md](../reference/findings/2026-10-10-report-duties-child-abuse-material.md),
  re-checked in [2026-11-20-csam-reporting.md](../reference/findings/2026-11-20-csam-reporting.md).
  What the project tells people is [content-policy.md](../legal/content-policy.md), linked last in
  Settings > Safety.
- Asking the operating system for a person's age:
  [2026-10-10-california-ab-1043-age-signals.md](../reference/findings/2026-10-10-california-ab-1043-age-signals.md)
  (never done: 10h).

---

## 7. Who can see your network address

An address gives a rough location and the internet provider. The survey (7.1 in the record) found
five ways it was given away. All five are closed; code cites two of them by number, so:

- **7.1 item 1:** the desktop app asked Google's address lookup on every connection. No Google
  server is in either app's default list now. The only outside lookup left is the one a person picks
  for themselves (10p).
- **7.1 item 5:** the desktop app loaded pictures from any website, and the website loaded
  link-preview pictures from the original site. Both load only from the message's own server by
  themselves.

### 7.2 What still uses WebRTC, and through what

| Feature | Connects through |
|---|---|
| Calls, voice rooms, with their screen and camera streams | The forwarder. Direct for your own address only if you choose it (10p) |
| One big file sent device to device | The forwarder ([files-server.md](files-server.md)) |
| Group messages | The relay, posted and polled every 4 seconds. The direct mesh between members exists but is never opened (`DIRECT_CONNECTIONS` is `false` in `src/net/webrtc.rs`; the website links only your own devices) |
| The website's data sync | Directly, between your own devices only |
| The Dev page's "P2P test" | Nothing while addresses are hidden; it says so |

### 7.3 Why a forwarder of our own

It was chosen over keeping Google, another company's STUN, a STUN responder alone, voice over the
WebSocket and an SFU (the options and their costs are in the record). With it nobody but our own
server sees an address, the packets stay encrypted end to end by WebRTC so the forwarder cannot hear
them, and the website needs nothing but `iceTransportPolicy: 'relay'`. Its cost is bandwidth: a
mesh room of N people forwards N times N minus 1 streams.

**Why the forwarder is not the 2026-08-07 incident again.** The harm then was a public, static
credential that let anyone relay traffic to any address on the internet
([INCIDENT-PLAYBOOK.md](../INCIDENT-PLAYBOOK.md)). The forwarder here has no public credential (each
one is tied to a signed-in identity and one room), and no outside destination at all: it only
connects two of its own allocations in the same room. There is nothing to reflect towards a victim.
`scripts/provision-vps.sh` asserts that the port is open and that only the relay listens on it, per
the incident's lesson that a fix is not shipped until something checks it ran.

### 7.4 The rules, step by step

1. **No port needed, built:** the address lookup runs only when a call or room starts; a
   direct-connection offer from a stranger is never answered; **both apps load a picture by
   themselves only from the message's own server** (the desktop's `ImageRoute`, the website's
   `linkPreviewPicture` for link previews), and any other site's picture waits for a click that
   names the site.
2. **The room-scoped forwarder with our own STUN responder on one UDP port, built:** calls and rooms
   go through it by default for everyone, and Google is in no list by default. A direct connection
   is an opt-in for one's own address (10p).
3. **While addresses are hidden, the group mesh and contact-card channels are not opened, built:**
   both have a path through the server (7.2). Data sync is own devices only.
4. **Later rungs.** For networks that block UDP (common at schools and workplaces), the forwarder
   can be reached over TLS on port 443: built 2026-12-08 (`src/relay/call_stream.rs`,
   `src/net/turn_stream.rs`), offered by a server whose operator has set `TURN_TLS_HOST`. Not built:
   see section 9.

In the protected setup, "Hide my address" is on and cannot be turned off.

---

## 8. Reporting someone

### 8.2 Reports the admins can check

The protocol is 10e; these are the reasons behind it.

- **By key, not name.** A report names the target's identity key.
- **Evidence you choose.** From a DM conversation you tick the messages to include. Each is the
  verified inner payload your client already holds: `{from, to, ts, text, sig}`. The relay checks
  the signature over `hum/dm/v2\n{from}\n{to}\n{ts}\n{text}` against the target's key. That proves
  the target wrote exactly that text and sent it to the reporter. A reporter cannot forge it or pin
  it on someone else. The relay never decrypts anything; the reporter hands over the readable copy
  by choice.
- What it does not prove, said to the admin on screen: the time is the sender's own clock (`ts` is
  sender-claimed), and the reporter chose which messages to include, so context may be missing.
- The other side of this, said to everyone in the privacy explanation: any DM you send carries your
  signature, so its recipient can prove to others that you wrote it. Reporting relies on this.
- **Public posts:** the report references the message (author key and timestamp); the server already
  has it, signed.
- **Group messages:** the signature covers the encrypted group object, so proof needs that epoch's
  group key, which would expose the whole epoch to the admin. So a group report goes to the group's
  creator by default (who can already read the group, 10j); a server report from a group carries the
  text without proof, and says so.
- **Reporting offers blocking** in the same dialog (on by default for DM reports).
- **Anti-abuse:** a limit an hour, one report of the same person a day, no self-reports, and nobody
  judges a report about themselves.
- The target is never told who reported them.

### 8.3 When it is more than a server matter

The reasons "a child may be in danger" and "someone is in danger" show, before sending, where to go
outside the app: emergency services, and the national reporting line for child exploitation for the
person's country (10e-ii). Server admins are volunteers, not police. The list is data
(`data/safety/outside_help.json`) and was fact-checked before it shipped, as Library guides are
([2026-10-09-outside-help-lines.md](../reference/findings/2026-10-09-outside-help-lines.md)).

---

## 9. What is not built

Planned here or asked for, and not in either app today:

- **A quiet Requests list for strangers' messages under "Anyone"** (10a). Requests holds contact
  requests and messages your own settings refuse. When a person sets Messages to "Anyone", a
  stranger's messages arrive in the ordinary list, with the warnings, held links and click-to-load
  pictures of 10g and 7.4 and the 20-a-day limit.
- **"Push only for friends' messages"**, a switch of its own beside the push switches for messages,
  mentions and tasks.
- **Hiding from the list of members in the chat** (6.2).
- **Named lists of people** such as Family (10a). Today each friend has their own ticks (10c-ii).
- **The `invite` kind** as a setting of its own (10c).
- **Your settings travelling between linked servers** as a signed setting, and calls that go server
  to server between people on two servers (10a). Today each server keeps your settings for itself.
- **Later call rungs** (7.4 step 4): an SFU with frame encryption if rooms grow large, and signing
  the call setup with the identity key, since today the encryption between two callers rests on the
  relay passing their call setup unchanged. Voice over the WebSocket was the planned fallback for
  networks that block UDP; the web-connection route built instead does that job.
- **Muting one person in a voice room for yourself, on the desktop app.** The website has it (their
  menu in the room: volume, mute).
- **Voices by distance in the shared world** (10a).

The first increment plan, with how each step was to be proven, is in the record.

## 10. The questions, and what was built

The eight questions first asked of the operator are in the record. His answers are 10a. The sections
after it are the specification each step was built from, corrected to what the code does. Code comments
name those steps by letter: A is the pass (10b), B who can reach me (10c), C Block (10d), D reports
(10e), E the forwarder (10f), F warnings (10g), G the protected setup (10h).

## 10a. The operator's answers (2026-10-09)

**Safe by default.** Verbatim: "I feel like we should default users to safe mode. Then people can
enable messages/calls from strangers. We should also add a way to select individuals or groups of
users or something of users that can message/call. Like I don't want most people calling me by
default. I prefer texts from strangers or maybe voice messages. I like being public but, calls are
very disruptive."

So the model is a **"Who can reach me" table**: one row per kind of contact, each with its own
audience, chosen from a short ladder. A stranger can still send a **contact request** that carries
only their name (no text, no links, no pictures), rate limited, which the person accepts or ignores;
accepting makes them a friend. That keeps people findable without giving strangers a channel for
content. The server enforces it without storing who is whose friend: the pass you give a person
lists what they may do. As built: 10c.

**Friendships do not expire.** Verbatim: "What happens when a friendship expires? What if we want to
remain friends forever? Like I never want to stop being friends with my parents and brothers." With
an end date, a person away longer than its lifetime would find their family's messages refused under
safe defaults until their app came back online and renewed. So a friendship pass has no end date; it
ends only when one of the two ends it (unfriend, block), and that withdrawal works at once through
the serial. Household permits keep their end dates.

**Our own address lookup (STUN) in the relay, and the port: yes.** "Let's do this." One UDP port
carries both our STUN responder and the room-scoped forwarder, Google is removed from every list,
and calls and voice rooms go through the forwarder by default. The port is the operator's to open;
`scripts/provision-vps.sh` asserts it. He opened it on both live servers on 2026-11-20
([call-forwarder.md](../admin/call-forwarder.md)). Public voice channels in the MMO are
server-routed by nature: only the server knows who is near whom, so it can forward each person only
the voices within earshot, which keeps bandwidth proportional to neighbours rather than to the crowd
(not built).

**Federation.** Every server runs its own STUN responder and forwarder (they are in the same
program), so a person's address is seen only by the server they chose to use. A call between
people on two federated servers goes from each person to their own server, and server to
server between them, rather than either person learning the other's address (not built).

**Questions 2, 3, 5, 6, 7:** the recommendations stand ("I'm liking where you're going"):
calls are narrower than friends by default (above), a blocked person is not told, friends-only
binds admins and mods too, the children's setup is called the "Protected setup" until the dated
legal findings exist (they do now, and the name stays: 10h), and reports are kept 90 days after a
decision.

## 10b. The friendship pass

Step A of the build. The format is the one in
[cryptography.md](../reference/cryptography.md), version 3 since 2026-11-21:

```text
preimage = "hum/friend/v3\n{audience}\n{issuer}\n{grantee}\n{serial}\n{may}"
audience = the address the issuer's app opened to reach this server
serial   = 16 random bytes, lowercase hex, chosen by the issuer's client
may      = the sorted, comma-joined subset of: call, give, invite, message, voice_message
pass     = {"aud":"...","may":"...","serial":"...","sig":"<base64 signature over the preimage>","v":3}
```

- **Bound to one server, by the address the person used.** The relay takes a pass only when its
  audience is one of the relay's own names (`src/relay/audience.rs`). Before version 3 the line was
  the server's did:hum, which came from the server's own `identify_challenge`, so a server claiming
  another's identity could collect passes good there. The household permit (v3) and the file pass
  (v2) are bound the same way.
- **No end date** (10a). Withdrawal is by serial: the issuer sends `cert_revoke {serial}` on its
  own signed-in socket, so no extra signature is needed; what the relay keeps is 5.3.
- **What the friend may do lives in the pass.** The relay rebuilds the preimage from its own
  facts (the recipient as issuer, the socket's key as grantee) plus the audience, serial
  and `may` the pass carries, checks the signature and that the serial is not withdrawn, and
  learns which kinds of contact this sender may use. Changing what a friend may do is a new
  pass (new serial) and a withdrawal of the old one.
- **What a new friend may do** (`FRIEND_PASS_DEFAULT_MAY`): `give,invite,message,voice_message`.
  (`give` took the place of `trade` on 2026-12-24, when trading left the game: a pass that names `trade` is refused, and each
  app's sweep gives its friends a new one.)
  Not call: calls come only from people the person chooses.
- **Every contact path carries the pass**: `dm_put`, `voice_call`, the call's
  signals and `dc_offer`.
- **An old format simply stops working**; each client gives fresh passes to its current mutual
  follows on first run (no compatibility branch, CLAUDE.md).
- **Tests:** the pinned preimage and the refusals in `pq_crypto.rs`; the website's builder against
  the Rust pin in `scripts/tests/friend-pass.test.js` and `friend-pass-web.test.js`;
  `scripts/pq-kat.mjs`; the relay's in `src/relay/handlers/msg_handlers_pass_tests.rs`.

## 10c. Who can reach me

**Kinds the relay enforces:**

- `message` (`dm_put`);
- `voice_message` (a `dm_put` its sender's app flags `voice_message: true`, since 2026-12-08:
  [voice-messages.md](voice-messages.md)). The relay sees only the flag, never what is sealed, so
  the recipient's app checks every voice message it opens against its own `voice_message` row too
  (`src/engine/reach.rs` `file_if_refused_in`): an app that left the flag off gains nothing;
- `call` (`voice_call` rings and the call's `webrtc_signal`s; a call with no word of it for 12 hours closes, one that both people say goes on is opened again after a restart, as
  long as the forwarder carries one);
- `give`: somebody near you in the game who holds a thing out to you ([game-modes.md](game-modes.md) 7.6);
- `name`: who is told your name in the shared world ([names-in-the-world.md](names-in-the-world.md)). Only `nobody`, `friends` and
  `anyone`; it lets nobody reach you, so no pass and no refusal is about it.

Not a setting: `invite` (group invitations travel as tickets people paste into messages, so the
message rule covers them); it stays a valid word in a pass for later.

**Audiences**, narrowest first, one per kind:

| Audience | Who gets through |
|---|---|
| `nobody` | no one |
| `chosen` | holders of a valid pass from you whose `may` includes this kind |
| `friends` | holders of any valid pass from you |
| `groups` | friends, plus people who share a P2P group with you (`p2p_groups_for_member` on both keys) |
| `anyone` | everyone (strangers still spend the daily knock budget) |

**Safe defaults** (a person with no saved settings): message `friends`, voice_message `friends`,
call `chosen`, give `friends`, name `friends`. New friends' passes carry `give,invite,message,voice_message`, so by
default no one can call until the person adds `call` to someone's pass. Admins and mods are bound too
(10a question 5): no exemption at these gates.

**Storage:** the relay's table `reach_settings (public_key TEXT, kind TEXT, audience TEXT,
PRIMARY KEY(public_key, kind)) WITHOUT ROWID`; a missing row means the default. Included in the account
export, deleted by the account erase. Per server for now (section 9).

**Protocol (exact names):**
- client to relay:
  `{"type":"reach_set","settings":{"message":"friends","voice_message":"friends","call":"chosen","give":"friends","name":"friends"}}`
  from the signed-in socket; any subset of kinds; unknown kinds or audiences refuse the whole set
  with a Private notice and change nothing.
- relay to client: `{"type":"reach_settings","settings":{...}}` with all five kinds filled in
  (defaults included), sent after a successful identify and to every socket of the person after
  every `reach_set`. It is the source of truth for what the Safety page shows.
- a sender refused for `message`, `voice_message` or `give` gets
  `{"type":"reach_refused","kind":"message","to":"<target key>"}` (the same for everyone refused, so
  it does not single anyone out, 4.7), with `"request": true` when what was refused was a contact
  request; nothing is stored or delivered. A refused `call` gets nothing back at all (it rings out,
  and stays consistent with hidden presence, BUG-172).
- `dc_offer`: the relay also refuses (silently) an offer unless the sender holds a valid pass
  from the target, shares a P2P group with them, or both are in the same voice room; this backs
  up the clients' own gate (BUG-171, BUG-173).
- **Contact requests.** An ordinary sealed DM (its inner payload is signed by the sender, as every
  DM's is), sent with `"contact_request": true` on the `dm_put`, whose inner text is the control
  marker `[[hum:contact-request:v1]]` followed by the JSON `{"name":"<sender's registered name>",
  "pass":"<the sender's pass for the recipient, as its JSON string>"}`. The pass is made by the
  requester for the recipient with the default `may`: asking someone to connect is consenting to
  hear back from them. (A first version held a name only and could not be signed or answered; the
  record says why it was dropped.)
  - **Relay:** lets a `contact_request` `dm_put` through whatever the recipient's `message`
    audience, except `nobody`, when the sender has a contact request left today
    (`CONTACT_REQUESTS_PER_DAY`, 5 per sender, separate from the 20 knocks), with the ordinary DM
    size limits. It stores nothing about who asked whom: the reply gets through because it carries
    the requester's pass.
  - **Recipient's client:** verifies the inner signature as for any DM, parses the marker,
    verifies the pass (issuer = the signed sender, grantee = itself, audience = its server's
    address), and shows only the sender's registered name as the member list knows it for that
    key (never the claimed `name` alone), with Accept, Ignore and Block; any other text is never
    shown. Accept follows back and sends its own pass, attaching the requester's pass as
    `friend_cert` on that `dm_put` so the requester's relay gate admits it. Ignore does nothing and
    tells no one. A request whose pass does not verify is dropped.
  - Clients still treat any DM from someone their own settings would refuse as a request
    (name only, text dropped), so a modified client gains nothing by skipping the flag.
  - **Two people who follow each other are friends, whichever came first (2026-12-24, BUG-748).** A
    request from somebody I follow is their answer: nothing is listed, their pass is kept, and mine
    goes to them if they hold none. Following somebody whose request is listed, or asking them back
    (Add, or the request that goes by itself), is accepting it, and no request goes. A request left
    waiting beside a follow is settled on the next connection, once the mailbox is read. A pass is
    its giver's follow too, since only a follower gives one and the follow notice itself may have
    been turned away. The one
    exception is somebody my pass is held back from, by the protected setup (10h) or because my
    other device withdrew it (R3 below): their request is listed, and Accept is my word. A block is
    never got round: it takes the follow back and the request off the list. (Native `settles_itself`,
    `take_listed_request`, `settle_requests`; web `requestSettlesItself`, `takeListedRequest`,
    `settleWaitingRequests`.)

**Clients (native first, web mirrors):**
- **Settings > Safety**: "Who can reach me", one row per kind (Messages, Voice messages, Calls,
  Gifts) with the five audiences in plain words ("Nobody", "People I choose", "Friends", "Friends
  and people in my groups", "Anyone") and, behind the row's ?, what each means (a short line under each row until
  2027-01-01: one line a setting, docs/design/settings-page.md, section 7). The
  ticks for each friend are 10c-ii.
- Contact requests appear in a Requests list, shown only when there is one.
- On `reach_refused` for a message: a notice in the conversation saying it was not delivered and
  why, and that a contact request goes by itself (next).
- **Changed 2026-12-20: the contact request goes by itself.** The operator, on the notice that
  followed his Follow: "Hey, when I click follow I get this prompt about not delivered. Can we just skip the "click to send" button and have it send anyways? Obviously he'll only accept/follow/friend me back if he wants but, it seems silly to have this extra step. Obviously I want to send the request."
  - **When:** when the person's own act is what the gate refused: their Follow (the card's Follow
    back, a friend code, and on the web also the member list's menu and `/follow`), or a message
    they wrote. The act marks the person (native `ReachUi.wants_request`, web `reachWanted`) for
    60 seconds, twice the 30 s wait for a put's answer; the refusal that follows sends the request
    (native `engine/reach.rs` `ask_by_itself`, web `chat-privacy.js` `reachAskIfWanted`). A pass
    the member-list sweep sends, a permit and an Unfollow notice never mark anyone, so their
    refusals send nothing (R7 below holds).
  - **Once per person:** never while a pass or request to them waits for its answer (R6: Follow
    back's pass is still on its way when the follow notice's refusal arrives, so the request goes
    when that pass's refusal comes back, from `put_answer.rs` `not_taken` and `settlePassPut`);
    never once one went (`RequestSent`, web `reachAsked`); never to someone not taking requests
    (`request: true`). A request the server does not confirm (rate, no answer) is not counted, and
    the person's next message sends it again; the 5-a-day budget is the relay's, unchanged. With
    the protected setup on, the request opens the PIN prompt as the button did.
  - **The notice's words** (data/i18n/en.json `chat.reach.refused`, `request_sent`,
    `not_taking_requests`, `request_not_confirmed`) say what happened and what becomes of the
    message: a refused message is kept only on the sender's own device, in their conversation,
    marked Not sent (the desktop app's row offers "Edit and send again"); no server keeps it and
    nothing sends it once they accept, so the notice says it can be sent again then. Holding it
    (on the sender's device, sent by itself when acceptance arrives) is a separate decision.
  - **Tests:** `src/gui/pages/chat/reach_tests.rs` and `scripts/tests/reach-web.test.js`.

**Tests:** the relay's in `src/relay/handlers/reach_tests.rs` and `msg_handlers_reach_tests.rs`; the
two apps together in `src/engine/crossing_tests/reach.rs`; the web in
`scripts/tests/reach-web.test.js`.

### 10c-ii. A tick per friend for Messages, Calls and Gifts (2026-10-10; Gifts took Trades' place on 2026-12-24)

**The model.** For each friend (someone I have given a pass), my choice of three ticks:
Message, Call, Give. A friend with no saved choice has the defaults: Message and Give ticked,
Call not (the same as a new pass, step A). The pass I give them carries exactly:

- `message`, `invite` and `voice_message` when Message is ticked (an invitation and a voice
  message are forms of messaging, and travel together),
- `give` when Give is ticked,
- `call` when Call is ticked.

A friend with all three unticked keeps a pass whose `may` is `invite` alone: the format refuses
an empty `may` (`FriendMay::from_words` in `crates/humanity-protocol/src/pq_crypto.rs`), and
`invite` gives nothing the relay enforces today. Unticking does not end the friendship: it is still
a mutual follow, and under "Friends" every friend still gets through.

**Changing a tick** re-issues that friend's pass the way the call tick does today (mint the new
pass with the new `may` first, then withdraw the old serial), so the relay honours it at once.
Unfollow and Block clear the friend's choices.

**Settings > Safety, "People I choose".** Each friend once, with three ticks labelled Message, Call
and Give. Above the list, one line: "These ticks count for a row set to People I choose." Under it,
which rows use them now, in plain words built from the person's settings, for example "In use now:
Calls. Messages and Gifts are set to Friends, so every friend gets through for those." or "Not in
use now: no row is set to People I choose." The "In use now" line sits directly under the note line,
both above the list. Rows not on "People I choose" are grouped by audience in the page's order into
one sentence each: "<Rows> are set to <Audience>, so <who> for those.", with <who> "no one gets
through" (Nobody), "every friend gets through" (Friends), "every friend and everyone in your groups
gets through" (Friends and people in my groups), "anyone gets through" (Anyone); lists read "A", "A
and B", "A, B and C". Each row's help under "People I choose": 'Only the friends you tick for
<Message, Call or Give> on your "People I choose" list can <verb>.', and for Messages also "Anyone
else can send a contact request that shows you only their name." The list holds everyone I have
given a pass. While a friend's pass is being re-issued, their ticks are held still and the row says
"(updating their pass)", so two quick clicks cannot race. With all three off, `invite` is the
filler, so ticking Call from there gives `call` alone.

**Where the choice is kept:** as its own note, 10n. The ticks are also on the friend's profile card
([per-person-controls.md](per-person-controls.md)).

## 10d. Block, on both clients

Block is the app's half of section 4, with the relay already doing its part: blocking someone
withdraws the pass you gave them, so under the safe defaults (10c) the relay refuses their messages,
calls and gifts from then on.

**What Block does, at once and without a confirmation dialog** (it is undoable):
1. Puts them on your block list, by their identity key, with the date and the name they went by.
2. Withdraws every pass you gave them (`cert_revoke` for each serial) and every permit (5.6),
   unfollows, clears your ticks for them, drops any request of theirs and anything still waiting to
   be sent to them, and takes them off the protected setup's list of friends. On your other servers
   the same happens the next time you are on each.
3. Hides everything from them on every path in section 4.5: DMs and knocks (dropped before they are
   stored, and no notification), contact requests (dropped, never listed), posts, replies, reactions
   and typing in channels (hidden by key), call rings (ignored silently, no reject sent), direct-connection offers (not answered), group messages (hidden by
   author key), and their figure and name in the game. A call with them ends.
4. Shows one line: "Blocked. You will not see anything from them. They are not told." Nothing is
   ever sent to the blocked person (4.7).

**Unblock** removes them from the list. It does not re-follow or re-issue a pass: becoming
friends again is a fresh follow or contact request, and neither can be sent to somebody still blocked.

**Where the list lives:** one encrypted file per identity on the device
(`src/net/block_list.rs`), the encrypted local store on the web (`web/shared/block.js` has its rules,
`web/chat/chat-dm-store.js` keeps it). It holds on every server.

**Every device with the same recovery phrase has the same list, a new one included** (2026-12-24,
BUG-437; until then a change went to the other devices as a note in one's own mailbox, which is gone
after 30 days, and a device set up from the phrase started with nobody blocked):

- *One mark for each person ever blocked*: when they were last blocked, when they were last unblocked,
  and the name they went by. The later of the two dates decides, and the block when both are the same.
  Two copies are joined person by person, each date the later one of the two. A change is always dated
  after both dates known, even by a clock that runs behind; two devices that change the same person
  before either has heard of the other go by their clocks. So copies can be joined in any order, any
  number of times, and a server that hands out an old one undoes nothing. One mark that is not as it
  should be is skipped, never the list with it.
- *Who a mark is about*: the first 8 characters of their identity key and the first 32 of the BLAKE3
  hash of the whole key. A list of whole keys (3,904 characters each) would not fit in a message. A
  server's bots are no people and cannot be blocked: their lines are the server's own.
- *Every server keeps a sealed copy* (`src/relay/handlers/block_lists.rs`, the table `block_lists`),
  under a key from the recovery phrase ([cryptography.md](../reference/cryptography.md)). It says what
  it holds as it signs a device in, before any mail is asked for, and to each of the person's sockets
  whenever that changes: `{"type":"block_list","data":"<base64>" or null,"version":N}`. A device that
  holds more answers with `{"type":"block_list_put","data":"<base64>","after":N}`, kept only over the
  version it read; otherwise it hears what is held now, joins it and puts again. A put the server could
  not write is answered with `failed` (below): told the old copy, each device would put again for ever.
- *A block that arrives does what one made here does* (steps 2 and 3): what this device gave the person
  is taken back at once. A block made with no server connected goes out as the next one signs the
  device in.
- *Unblocking gives nothing back, on any device*: one that was off for both the Block and the Unblock
  still takes back what it gave before them, on each server as its store is next opened. A block that
  stands takes back everything; one since lifted takes back only what is dated up to it, so a friendship
  begun again on a device that has not heard of the block yet stays when it does. The follow, each pass,
  a choice, a permit and a request go by their own dates, a follow by when it (or the contact request that
  made it) was signed. A pass from after the block goes too when the follow it stood on does, since the
  apps renew passes by themselves, and when it allows more than the choice left for them. A
  follow, a pass, a choice or a building permit of my own that is read later and was made before the
  last block is not taken up, and such a pass or permit is withdrawn: the device that gave it may be
  gone.
- *What is given after an Unblock counts, on every device*: only the date of the block is compared, so a
  second Unblock made elsewhere takes nothing away; and what is given to somebody ever blocked is dated
  after that block, though a device whose clock runs ahead made it. A block is dated after everything the
  device knows was given to that person, for the same reason.
- *Nothing that waited goes to somebody blocked*: a direct message written with no connection, before the
  block, never goes, not even once they are unblocked, and reads "Not sent: you blocked them." One that
  was already on its way has gone. The same goes for a note about a file (a cancel, say) that waited to
  go to them; one for somebody else is never held up by it. Writing to them while they are blocked is
  refused, with a line that says to unblock them first.
- *A list that cannot be read is said, never taken for an empty one*: when a server could not read its
  copy or keep a new one (`{"type":"block_list","failed":true}`, and it is given nothing), when a copy does not open (it
  is written over by what this device knows), when a server signs the device in without a word of it,
  and when the device's own file is damaged. The people blocked on this device stay blocked, a line says
  that somebody blocked only elsewhere may still get through, and Settings > Safety repeats it while it
  lasts and the server is still one of the person's.
- *What the server's copy names*: the 600 people changed last, padded to a power of two (1 to 64 KB).
  A device's own list has no limit.

**What this cannot do, plainly:** a server sees that a person keeps a list, when it changes, and its size
to the next power of two. It also takes back the passes, so one that writes down what it handles can tell
that whoever lost a pass at the moment the list changed was blocked, not only unfollowed. **Nothing is
carried over from the notes used before 2026-12-24**: whoever was blocked with an older version has to be
blocked again, and the list says so under its last name, in both apps (`safety.blocked_afresh`). A new device does not learn of the people blocked before the latest 600. What a person gives
on one device while another device's block of the same person stands, unheard, and is then lifted, is kept
or taken back by those dates alone; taken back, they have to be befriended once more. Two devices that share no server cannot tell each other. A server that hides
the list, or hands out an old one, cannot be caught at it by a new device; one that already knows of a
block keeps it. **A device added with a link code has a key of its own, so it is not reached by this**:
what it gave stays until the person blocks there too, and both apps say so (`person.other_devices_note`).

**Where Block appears** (native first, web mirrors): beside Report in a message's menu, in the DM
conversation header, in the member list's menu for a person, on their profile card, and on a contact
request; the web also takes `/block <name>`, `/unblock <name>` and `/blocklist`. **Settings > Safety >
Blocked people**: the list by the name each went by when they were blocked (or the start of their key),
each with Unblock and the date blocked. The name comes from the list, so no server is asked who the
blocked people are.

**Tests:** `src/net/block_list_tests.rs` (the list), `src/engine/block.rs` (what a block does),
`src/engine/crossing_tests/block.rs`, `src/engine/crossing_tests/put_answer_parity.rs` (two devices and a
server in the background), `src/engine/household_tests.rs` (building permits),
`src/gui/pages/chat/outbox_tests.rs` (what waited), `src/relay/features.rs`
(`a_block_list_reaches_every_device_of_its_owner_and_nobody_else`), `scripts/tests/block-web.test.js`,
`scripts/tests/chat-outbox-web.test.js`.
Both apps open the same example list, `scripts/tests/fixtures/block-list-v2.json`.

## 10e. Reports the admins can check

Section 8 has the reasons; this is the protocol both clients and the relay build. Reports are kept
90 days after a decision (10a).

**Reasons** live in `data/safety/report_reasons.json`: an ordered list of `{ "id", "label", "help"
}` with ids `spam`, `scam`, `harassment`, `threats`, `hate`, `unwanted_sexual`, `impersonation`,
`child_danger`, `someone_in_danger`, `copyright`, `other` (`copyright` is the takedown route of
web/pages/rules.html). For `child_danger` and `someone_in_danger` the `help` text says, before
sending: "If anyone is in danger right now, contact your local emergency number. This server's
admins are volunteers, not police.", and the outside lines show too (10e-ii).

**Evidence items**, chosen by the reporter:
- `{"kind":"dm","from","to","ts","text","sig"}`: a DM's verified inner payload, as the reporter's
  client already holds it after opening the seal. The relay checks the signature over the DM's inner
  preimage, rebuilt byte for byte, against the TARGET's key, with `from` = target and `to` =
  reporter. Proven items are marked `checked: true`; anything else `checked: false` and kept.
- `{"kind":"post","from","timestamp"}`: a public post; the relay looks it up in `messages` by
  author key and timestamp and stores the text it has.
- `{"kind":"group_text","from","ts","text"}`: from a P2P group; stored unproven and labelled so.
- `{"kind":"media","id"}`: a file on the Media page (2026-10-11,
  [files-showcase.md](files-showcase.md)).
- At most 20 items, and at most 64 KB of evidence in all. A report whose item or note holds the
  marker of an encrypted file is refused, because the marker carries the file's key.

**Protocol:**
- client to relay: `{"type":"report_v2","target","context","reason","note","evidence":[...],
  "ts","sig"}`, `context` one of `dm`, `post`, `group`, `profile`, `media` or `world` (then `target` is the server's code for that person, [names-in-the-world.md](names-in-the-world.md)); `note` at most 500
  characters; `sig` the reporter's signature over
  `"hum/report/v1\n{reporter}\n{target}\n{reason}\n{evidence_hash}\n{ts}"`, where
  `evidence_hash` is the lowercase hex BLAKE3 of the `evidence` array serialised exactly as sent
  (the relay hashes the JSON text of the `evidence` value as it received it; clients send compact
  JSON) and `reporter` is the signed-in socket's key. Refused (with a Private notice): a bad
  signature, an unknown reason, a self-report, more than 3 reports an hour from one reporter, or
  a second report of the same target by the same reporter within 24 hours.
- relay to reporter on success: `{"type":"report_received","id"}`.
- admins and mods: `{"type":"reports_list","state":"open"|"decided"}` returns
  `{"type":"reports","state":"open"|"decided","items":[...]}` with each report's id, target key and
  name, context, reason, note, evidence (with `checked`), created time, state, and decision. The
  reporter's identity is included only for admins (mods see "a member", and not whom a DM was sent
  to or its signature), and the target is never told who reported them. **An admin or moderator who
  is the target is never sent that report, never told there is one, and cannot decide it.**
- `{"type":"report_decide","id","decision","note"}`, `decision` one of `dismiss`, `warn`, `mute`,
  `kick`, `ban`, `delete_post` or `hide_and_keep` (`delete_post` deletes the reported post;
  `hide_and_keep` takes it out of view and keeps a copy sealed to the server's owner, and carries
  the decider's own signed `action`: [hide-and-keep.md](hide-and-keep.md)), carried out through the
  existing moderation path (`handle_mod_action` and its storage) so its rules (a mod cannot act on
  an admin, and so on) still apply; the report records reviewer, decision and time. Admins and mods
  only.
- Storage: the table `reports_v2`, culled 90 days after `decided_at` by
  `src/relay/storage/expiry.rs`; a report whose post is held is kept as long as the held item. Open
  reports are not culled. In the reporter's account export; on the reporter's account erase the
  reporter key is blanked, the report stays for the admins. The `/reports` command reads the same
  table.

**Clients (native first, web mirrors):**
- **Report dialog** from a message's menu, a DM conversation's header, and a person's entry in
  the member list: the reasons from the data file (with their help text shown when chosen), an
  optional note, and for a DM report a list of that person's messages in the conversation to
  tick as evidence (the most recent one ticked by default); for a post, the post itself.
  "Also block them" is ticked by default for DM reports (it runs 10d's Block).
- **Reports, for admins and mods**: Server Settings > Moderator > Reports on the desktop; in the web
  chat, `/reports` or View Reports in the command palette (`web/chat/chat-reports.js`). Open and
  decided lists, each report's evidence with a "Signature checked: sent by <name> to the reporter"
  badge on proven items and "Not proven" on the rest, and the decision buttons. The page says what a
  checked signature does not prove: the time is the sender's own clock, and the reporter chose which
  messages to include.
- The privacy explanation gains one sentence: any direct message you send carries your
  signature, so the person you sent it to can prove to others that you wrote it.

**Tests:** `src/relay/handlers/reports_tests.rs`, `src/relay/storage/reports_tests.rs`,
`scripts/tests/report-web.test.js`.

### 10e-ii. Help outside this server, in the report dialog (2026-10-10)

The per-country lines (section 8.3) come from four dated findings:
`docs/reference/findings/2026-10-09-outside-help-lines.md` (18 countries), since 2026-12-23
`docs/reference/findings/2026-12-23-emergency-and-crisis-lines.md` (Hong Kong, Macao, mainland China,
Singapore and Taiwan), since 2026-12-25
`docs/reference/findings/2026-12-25-emergency-numbers-spanish-speaking-countries.md` (Argentina to
Venezuela, 14 countries) and, since 2026-12-31,
`docs/reference/findings/2026-12-28-emergency-numbers-22-countries-and-a-second-look.md` (Austria to
Ukraine, 15 countries, and El Salvador's 132 and 913): 52 countries and places in all. The last three have
emergency numbers only, so their `child_report` is null. The data is
`data/safety/outside_help.json`: `researched` (the date the oldest numbers were checked), `default` (for any country not listed:
`emergency_text` instead of a number, and the INHOPE list for child reports), and `countries`, each
`{code, name, emergency, also?, child_report (or null), note?, source}`. Both clients read it
(native from `crates/humanity-core/src/embedded_data.rs`, beside the other safety files; web from
`/data/safety/outside_help.json`).

**When it shows.** In the report dialog, when the chosen reason is `child_danger` or
`someone_in_danger`, under that reason's help text: a block titled "Help outside this server".
Never for other reasons.

**What it shows.** A country picker ("Country: <name>", the listed countries by name, then
"Another country"), and for the chosen entry:

- the emergency number, large, with "Emergency:" before it (for "Another country", the
  `emergency_text` sentence instead),
- each `also` entry (its number and what it is for),
- for `child_danger`, the `child_report` body's name as a link that opens in the browser
  (for a country whose `child_report` is null, the default's INHOPE link with "Find the hotline
  for your country"); for `someone_in_danger`, the child line is shown too, smaller, after the
  emergency number,
- the entry's `note` when it has one,
- one small line: "Numbers checked on <researched>. If one is wrong, tell us." (the date from the
  file, never typed into the code).

**Which country first.** The last one this person picked on this device, kept in local settings
(native config; web localStorage, wrapped in try/catch). With none saved: the region of the
device's language setting when it names a listed country (web `navigator.language`, for example
`en-GB` gives GB; native the same from the OS locale if the app already reads it, otherwise
skip this step), else "Another country". **Never look up the person's location** (no IP lookup,
no location service): the choice stays on the device and is never sent with the report or
anywhere else.

**In the words both apps share.** For a listed country whose `child_report` is null, the link text
is "Find the hotline for your country" and the default's INHOPE name is its hover text; "Another
country" is the default entry itself, so its link shows the default's own name. Before the child
link: "To report a child being sexually exploited or abused online:" (the data file's own
description of the field). Each `also` line reads "<number>: <what it is for>". The date shows
exactly as the file writes it. Order, for both reasons: the emergency number, the `also` lines, the
child line (smaller for `someone_in_danger`), the note, the date line. Only `https://` links are
taken from the file, so a damaged file cannot put another kind of address behind a hotline's name.
"Another country" is a saved choice too (stored as `other`); a saved code no longer listed falls
through to the next rule. The language region skips a script or extended-language subtag
(`zh-Hant-TW` reads as TW); a numeric region such as `es-419` names no one country. The desktop app
has no language step: its first country is the saved choice, else "Another country". The country is
never part of the report frame.

**Tests:** `src/net/outside_help_tests.rs`, `scripts/tests/outside-help-web.test.js`.

## 10f. Our own STUN and the room-scoped call forwarder

How it is built, with every limit, is [calls-and-voice-rooms.md](calls-and-voice-rooms.md); how a
server opens the port is [call-forwarder.md](../admin/call-forwarder.md). The rules here are what
protects a person:

- **One UDP port**, `TURN_PORT` (default 3478), bound to `TURN_BIND`; every dev rig and test binds
  `127.0.0.1`. It answers STUN Binding (RFC 5389) and forwards calls, and nothing else. Answers are
  rate limited per source address and in total, and a reply is never larger than the request plus a
  few dozen bytes, so it cannot be used to flood anyone.
- **Relayed addresses are virtual**: each allocation gets the public host's address with a unique
  virtual port, never bound to a socket. A permission, a channel or a Send is accepted ONLY for a
  peer address that is another live allocation of the SAME room, call or file transfer; anything
  else is refused (403) and nothing is ever sent to an address outside the forwarder. So the
  forwarder cannot reach the outside internet at all, which is what made the 2026-08-07 reflector
  possible.
- **Credentials, over the signed-in socket only:** the client sends
  `{"type":"call_credentials","room":"<voice room id>"}` or
  `{"type":"call_credentials","call":"<the other person's key>"}` (or asks for a file transfer it
  holds a file pass for). The relay answers only if the asker is in that voice room (its live
  roster) or in an open call with that person: `{"type":"call_credentials","room"|"call",
  "urls":[...],"username","credential","ttl":3600}`. The `username` is
  `<expiry>:<scope>-<nonce>`, where the scope is a keyed hash, so it says nothing about which room
  it is for. The credential dies with the process, and an allocation made with it belongs to that
  room. Anyone else gets `{"type":"call_credentials",...,"refused":true}` and a Private notice that
  does not say why.
- `/api/turn-credentials` (HTTP, unauthenticated) returns only our own STUN entry, never TURN, never
  another company.
- **Both clients connect relay only** by default (web `iceTransportPolicy: 'relay'`; the desktop
  offers only relayed candidates). Until the relay-only connection can form, the clients say so
  plainly ("Calls go through the server to keep your address private; this server is not set up
  for that yet.") rather than falling back to a direct connection.
- **The P2P group mesh and contact-card channels are not opened** while addresses are hidden (7.2).
- **The port asserts itself:** `scripts/provision-vps.sh` sets `TURN_PORT` and asserts after start
  that only the relay listens on it. The firewall rule is the operator's. A server that listens on
  every interface and names no public host starts no forwarder (BUG-322).

**Tests:** `src/relay/call_forwarder_tests.rs`, `call_forwarder_net_tests.rs`,
`call_credentials_tests.rs`, `call_stream_tests.rs`; `scripts/tests/calls-through-server.test.js` and
`calls-over-443.test.js`.

## 10g. Warnings, and the recovery-phrase guard

Section 6.3 is the design; this fixes what both clients must do identically. The patterns live
in `data/safety/warnings.json` (read by both clients, built into the desktop app).

**Matching, identical on both clients.** Normalise a text by lower-casing it and turning every run
of characters that are not letters or digits into one space, then trimming; normalise each phrase
the same way. A message matches an entry when `" " + text + " "` contains `" " + phrase + " "` for
any phrase in `any`. So "I'm an admin!!" matches the phrase "i'm an admin" (both become "i m an
admin"), and "admin" never matches inside "administer". Letters and digits are Unicode-aware and
identical on both clients: Rust's `char::is_alphanumeric` (the Alphabetic property or a numeric
category) and the JavaScript class `/[^\p{Alphabetic}\p{N}]+/gu` (CORRECTED in review, 2026-10-10:
the first version said `\p{L}`, which treats combining marks such as Devanagari vowel signs as
separators where Rust keeps them as part of the word; the shared cases include one that tells the
two apart). Both clients lower-case with their standard Unicode lower-casing.

**Where warnings show:** under a received direct message, and under a message in a P2P group,
when its sender is someone the entry `applies_to`. `friends` means a mutual follow (you follow
them and they follow you), the same test both clients already use when they give passes;
everyone else is `strangers`. Not on public channel posts in this step (too noisy for words
like "urgent"), and never on your own messages. Each matching entry shows once under the
message: its `title`, `explain` and `advice`, and a "Got it" that hides it for that message.
Several matching entries show in the file's order.

**Links from strangers:** a direct message from a stranger that contains a link shows one line
under it, "<name> is not your friend. Links open only when you choose.", and the link opens only
after a click on that line's Open button.

**The switch:** Settings > Safety, "Warnings on messages", On by default; Off hides the warnings.
The line about a stranger's link stays: it is a hold on the link, not a warning. "Got it" and Open
count until the app closes. With the protected setup on, a friend's message gets the strangers'
entries too (10h).

**The recovery-phrase guard (always on, no switch, no "send anyway").** Before anything you
write is sent (a direct message, a channel post, a reply, a group message, a contact request's
name, a profile field), your own client checks it against your own recovery phrase: normalise
both the same way as above; if the text contains a run of 4 or more of your phrase's words
consecutively and in the phrase's order (words made only of digits are left out of the text
first, so a phrase pasted as a numbered list, "1. word 2. word ...", the way backup screens show
it, is still caught; added 2026-10-10), the send is stopped and nothing leaves, with: "This is
your recovery phrase. Anyone who has it owns your identity and everything in it. Nobody
legitimate will ever ask for it. Remove it to send the rest." The phrase is derived on the
device from what the client already holds (never stored anywhere new, never sent anywhere).
When the identity is locked and the phrase cannot be derived, the guard cannot run; say nothing
and let the send go as today.

It also runs on edits, file names, searches, channel names, market listings, proposals and the notes
of a report. A message carrying an encrypted file's marker shows no warning, because its text is the
marker.

**Tests:** the matcher runs over one shared list of cases in `scripts/tests/fixtures/`, in Rust
(`src/net/warnings.rs`) and in Node (`scripts/tests/warnings-web.test.js`), so the two cannot drift.

## 10h. The protected setup

Sections 6.1, 6.2 and 6.5 are the design; the dated finding
`docs/reference/findings/2026-10-10-childrens-online-safety-rules.md` (its section 6 and its
last section) changed them where it disagreed, and this section is what is built, native and web
against the same words.

**What it is, in its own words.** A PIN lock on this device's safety settings, which a parent
or carer can apply for someone they look after (or anyone for themselves). It never checks age,
never tells any server anything, and is never described as making anything safe. The name stays
"Protected setup" (10a). Settings > Safety gains a "Protected setup" section with the button
"Turn on the protected setup" and, under it, the finding's sentence 1: "The protected setup locks
these safety settings with a PIN on this device. It does not check anyone's age, and no setting
can make an app, or the people in it, safe."

**Words.** Everything on screen for this feature, and any public copy about it, avoids the finding's
list (section 6, "Words and claims to avoid"), which the preset's `avoid_words` holds: never "kid
safe", "child safe", "safe for kids", "family safe", "safe space", "child-proof", "protects your
child", "compliant", "certified", "approved by", "verified", "filters", "blocks predators", "detects
grooming", "moderated", "monitor", "collects no personal information", "no personal data",
"anonymous", "parental consent", and never "for kids" or "for children". A test on each client holds
the feature's strings to that list.

**The preset is data:** `data/gui/safety_presets.json`, read by both clients. One entry,
`protected`, with: `reach` (`message: friends`, `voice_message: friends`, `call: chosen`, `give:
friends`), `warnings_on_friends: true`, `pictures_from_non_friends: "never"`, `public_rooms:
"read_only_only"` (see below), the PIN rules, and EVERY word this feature puts on screen:
`sentences` (the reading step), `summary`, `review_intro`, `status_line`, `routes_line`,
`public_rooms_hidden_line`, `public_rooms_explain`, `picture_hidden_line`, `accept_needs_pin`,
`forgot_pin_explain`, `labels`, and `avoid_words`, the list each client's words test reads. **The
words on screen are the file's**; this document does not copy them, so the two cannot differ.

**Turning it on, in order:**
1. **Read.** The sentences from the preset, in order, and "Continue".
2. **Choose a PIN.** 4 to 12 digits, entered twice. Stored only on this device, as a verifier:
   PBKDF2-SHA-256, 600,000 iterations, a random 16-byte salt (native in `protected_setup.json` beside
   its config, `src/net/protected_store.rs`; web in localStorage), never the PIN itself.
3. **Review who can already reach this device** (closes the gap the finding names after the
   Messenger Kids case: friends made before the setup would otherwise stay). One list each:
   friends (everyone holding a pass from me), groups I am in, voice rooms saved or joined. Each
   with Remove (for a friend: Unfollow, which withdraws their pass; for a group or room: Leave).
   "Keep the rest" goes on. Only after this step may anything say "friends you approve".
4. **Apply.** The preset's reach settings go out as an ordinary `reach_set` (any adult could send
   the same); the rest is local. Nothing else is sent: no flag, no "protected" field, in any frame.

**While it is on, these need the PIN** (a small PIN prompt; three wrong PINs in a row wait 60
seconds before the next try):
- changing a "Who can reach me" row (narrowing one included) or a "People I choose" tick;
- making a friend in any way: Follow, Follow back, accepting a contact request, sending one, making
  or redeeming a friend code, typed `/friend-code` and `/redeem` included;
- joining a group by ticket, starting a group, and making or copying a group's invite ticket;
- joining a voice room;
- showing the recovery phrase or any copy of the identity;
- turning warnings off, or the pictures rule down;
- showing public rooms;
- changing the PIN, and turning the setup off.

**Never locked:** Block, Report, Unfollow, leaving a group or room, muting, ignoring a request,
turning warnings on, making the pictures rule stricter, hiding public rooms: anything that reduces
who can reach this device. Unblock is not locked either.

**What changes on screen while it is on:**
- Warnings on messages show for friends too (the `friends` audience entries plus the
  `strangers` ones), and cannot be switched off without the PIN.
- Pictures and files from non-friends are not shown at all; a line says so. Friends' still follow
  the click-to-load rule.
- Public rooms: only read-only rooms (such as #announcements) are listed; the rest are hidden, with
  one line in the channel list saying so. Showing them needs the PIN, and the setup screen says what
  showing them means.
- Contact requests show the name with "Accept (needs the PIN)" and "Ignore".
- **An always-visible line** (the finding's ICO standard 11 point: the person is told), at the
  top of Settings > Safety and as one line in the chat sidebar (native) or above the direct
  message list (web). Its words (`status_line`) do not depend on who turned it on.
- `routes_line`, in Settings > Safety while the setup is on, names the routes that stay open: groups
  kept at the review, read-only rooms, and the notices of the server's admins.
- Calls are always Private (10p).
- Nobody new is let into this person's home: no household permit is given, and no copy of a home is posted or sent
  (`net/protected.rs` `permit_allowed`, `home_copy_allowed`). Refused outright, with or without the PIN.

**Forgot the PIN.** "Forgot the PIN?" asks for this identity's recovery phrase; when it matches
the phrase this device derives, a new PIN may be chosen (the setup stays on). The screen says before
the person starts that whoever keeps the recovery phrase can change the PIN.

**Per device, never synced.** The setup's state lives only on this device: it is not put in the
self-sync notes Block uses, not in the vault backup, and not in any export sent to a server.

**Never asks the operating system for an age.** No call to Windows' `GetUserAgeRangeAsync`,
Apple's Declared Age Range or any other age interface, not to switch the setup on, not "to be
safe": California's Civil Code 1798.501(e) (in force 1 January 2027) forbids a person not
required to request an age signal from requesting one, and the project is probably not required
(`docs/reference/findings/2026-10-10-california-ab-1043-age-signals.md`). A store listing would
change that answer and needs its own decision first.

**As built (both clients, 2026-10-10).** Choices where the plan was open, the same on both clients:
- **An approved list.** While the setup is on, a pass is minted only for friends the PIN holder
  let be one (kept in the review, or befriended with the PIN), so a follow made before the setup
  and followed back later makes no friend without the PIN; Unfollow and Block take someone off.
- A "friend" for the pictures rule is a mutual follow who also holds a pass from me; before the
  local store loads, nobody counts.
- Exactly one `reach_set`, at turn-on; none again on reconnect. Turning it on needs a live
  connection, and turns warnings on.
- A damaged stored state counts as ON with no PIN that matches (fail closed); only the recovery
  phrase can then set a new PIN. A settings import (web) cannot turn it off or replace the PIN.
- **Showing the recovery phrase needs the PIN**, and so does everything the phrase can be read
  back out of: the device-link QR or code (it carries the seed), and on the web the encrypted
  backup and the identity file, the onboarding guide's phrase step, and the separate settings
  page (which refuses with the preset's `phrase_needs_pin` line). **"Forgot the PIN?" takes only
  the phrase of the identity the setup was turned on under**: otherwise the person it protects
  could read the phrase, or make a new identity, and set their own PIN. A missing or malformed
  recorded identity, which only damage leaves (turning it on always records one), falls back to
  the identity in use, so a damaged setup can still be opened by its phrase rather than locking
  for good; on the web the only other way out would be clearing the site's data, identity and all.
- Web hides the federated server list with public rooms (each entry leads to another server's
  public rooms); the desktop app has no such list in the chat.

**Known limits, said here so nobody mistakes them for promises.** Reach settings are per
server: the `reach_set` goes to the server connected at turn-on, and the review lists that
server's friends (a new server starts at the safe defaults, which equal the preset's, and its
rows need the PIN to change). Deleting the app's settings files or the browser's site data
removes the lock along with everything else on the device, which is what the preset's sentence
about "this app on this device" says.

**Tests:** `src/net/protected_tests.rs`, `src/engine/protected_tests.rs`,
`scripts/tests/protected-web.test.js`. What they must cover, item by item (10h's proof list), is in
the record.

## 10i. An admin erases another person's data (2026-10-10)

Why: the children's finding (`docs/reference/findings/2026-10-10-childrens-online-safety-rules.md`,
judgement call 7) notes that a server operator who learns a member is under 13 is expected to
delete that child's information, and that today only a person can erase their own data. The same
tool serves a person who asks the admin to remove them when they cannot reach their own device.

**Who:** an admin (role `admin` or `owner`) of this server, from a signed-in socket. Moderators
cannot: erasing is not undoable, and it is the admins who answer for the server.

**Protocol (exact; relay and both clients build against it):**
- client to relay: `{"type":"admin_erase","target":"<their public key>","confirm_name":"<their
  registered name, typed>"}`.
- Refused with a `Private` notice, and nothing changed, when: the sender is not an admin or the
  owner; the target is the sender (use the ordinary erase in Settings); the target is an admin or
  the owner (demote first, the same rule the self-erase has); the target has no account here; or
  `confirm_name` is not exactly their registered name (trimmed).
- On success the relay does exactly what the self-erase (`handle_account_delete`) does for the
  target, in the same order: `remember_erase`, `leave_world_for_erase`, `delete_account`, the
  member list re-sent, and last an `AccountErased` to the target's own clients, which gains a
  field `by_admin: true` (default false; the self-erase sends false) so their client can say
  "A server admin erased your data from this server. Local data on your own devices is
  untouched." instead of the self-erase words, and disconnects as it does today.
- The admin gets `{"type":"admin_erase_done","name":"<the name they
  typed>","receipt":[["<table>",<rows>],...],"partial":<bool>}`, the same per-table counts the
  self-erase reports.
- The server log line names no key and no name, as the self-erase's does: "An admin erased an
  account (<counts>)". The account's withdrawn passes and its erased-account fingerprint follow
  the self-erase's rules (kept, keyed, naming nobody).
- The person's profile stays on the servers this one is linked with (added 2026-10-12, BUG-191
  Wave 2B). Their own erase carries a withdrawal of that copy, signed by their own app, which the
  relay passes on to the linked servers before it erases (`handle_account_delete`, then
  handlers/profile.rs `withdraw_on_erase`). Only the person's own key can sign a withdrawal, so an
  admin's erase cannot carry one: the copy on the linked servers stays until the person withdraws
  it (going unlisted, or erasing their own account, on a server where they still have one). The
  confirm says so.

**Clients (native first, web mirrors):** where an admin already manages a member (native Server
Settings' member list; web, the admin's member menu or admin page, whichever already holds kick and
ban), an "Erase their data" action, shown only to admins and the owner, opening a confirm that says
what it does and does not do: "This deletes everything this server stores about <name>: their
messages, profile, uploads, membership and settings. Reports, bans and mutes about them are kept, as
when someone erases their own account. It cannot be undone. Their profile stays on the servers this
one is linked with, because only their own app can take it off there. It does not touch anything on
their own devices, and it does not stop them joining again (ban them too for that)." with a field to
type their name and an "Erase" button that is enabled only when the typed name matches. The confirm
says what is kept because the erase keeps moderation records about the person, as the self-erase
does. Show the receipt when `admin_erase_done` arrives, ONLY for an erase this device asked for (one
ask per member, matched by the name typed, used up by its receipt) and marked as the server's words,
never as the app's: a relay's unasked receipt must not speak in the app's voice (desktop
`net/admin_erase.rs` `on_frame`, website `chat-ui.js` `showAdminEraseReceipt`).

**Tests:** `src/net/admin_erase.rs`, `scripts/tests/admin-erase-web.test.js`, and the relay's in
`src/relay/handlers/account_erase.rs`.

## 10j. A report about a group reaches the group's creator (2026-10-10)

Why: a peer-to-peer group's messages are encrypted for the group, so a server's admins cannot
read them or check who wrote them (step D stores such items "Not proven"), and they cannot remove
anyone from the group either. The group's creator can do both: they hold the group's messages
in their own copy, and they are the one who admits and removes members
(`src/relay/storage/groups_p2p.rs`, the creator is the group's sole admin today).

**The report dialog, for a group message:** a choice "Send this report to", with "The group's
creator" (default), "This server's admins", and "Both". "The group's creator" is not offered when
the reporter is the creator or the reported person is the creator; then only the admins remain,
and a line says why ("You created this group: remove them from the group's member list." or
"The person you are reporting created this group, so this goes to the server's admins.").

**To the creator: a sealed DM** (an ordinary sealed v2 DM, so the relay sees nothing of it) sent
with `"group_report": true` on the `dm_put`, whose inner text is the marker
`[[hum:group-report:v1]]` followed by the JSON
`{"group_id","group_name","target","reason","note","items":[{"id","from","ts","text"}]}`, where each
item names a group message by its signed-object id and repeats its sender, time and text as the
reporter's copy shows them. Reasons are `data/safety/report_reasons.json`'s ids. At most 20 items
and 16 KB of inner text; a file is never included (the step D rule).

**Relay: one narrow exception to "who can reach me".** A `dm_put` with `group_report: true`
passes the recipient's `message` audience (except `nobody`) when the sender and the recipient
are both active members of some group whose creator is the recipient
(`p2p_groups_for_member` for both keys, and the group's `creator_pubkey`), with 3 group
reports a day per sender (separate from knocks and contact requests). Anything else carrying the
flag is treated exactly as the same message without it. The relay stores nothing about who reported
whom.

**The creator's client:** verifies the inner signature as for any DM, parses the marker, and
checks each item against its OWN copy of the group: an item whose id is found, with the same
sender, time and text and a valid signature on the stored object, is marked "Found in your copy
of the group, signed by <name>"; anything else "Not found in your copy" (shown, never dropped). A
report about a group the creator does not hold, or from someone not in it, is dropped. Shown in
Settings > Safety under "Reports about your groups" (and as a count on the group), each with the
group, the reported person, the reason, the note, the items, and the actions "Remove them from
the group" (the existing remove path), "Block them", and "Dismiss". The reporter is named to the
creator (a group report is between members who already see each other; there is no way to hide
the sender of a sealed DM from its recipient), and the dialog says so before sending: "The group's
creator will see that you sent this." Kept on that device until dismissed, never synced to a
server.

**Tests:** `src/net/group_report_tests.rs`, `src/engine/group_report_tests.rs`,
`src/relay/handlers/reach_group_report_tests.rs`, `scripts/tests/group-report-web.test.js` (which
reads the words of this section).

**As built (web first, 2026-10-10; the desktop app matches these words).** The words and rules
are `web/shared/group-report.js`, tested by `scripts/tests/group-report-web.test.js`.
- *A third admins-only case:* when the creator cannot be found out (the group's own signed
  `group_v1` record does not load, or its signature does not check), only the admins remain, with
  "Who created this group could not be found out here, so this goes to the server's admins." While
  it is being found: "Finding out who created this group..." and Send waits.
- *The dialog:* "Send this report to" sits under the first line, which follows the choice: "This
  goes to the group's creator.", "This goes to the group's creator and to this server's admins and
  moderators." or the admins' line as before, each ending "<name> is not told who reported them."
  Under the group message, step D's not-proven line shows when the admins are chosen, and "The
  group's creator can check these words against their own copy of the group." when the creator is.
  The note reads "What the group's creator should know" or "What they should know" for Both. After
  sending: "Report sent to the group's creator." If the server refuses it (a `reach_refused` for
  the creator within a minute): "Your report did not reach the group's creator: this server did not
  let it through. You can send it to this server's admins instead." For Both, both are built
  before either is sent. No self-copy goes to the reporter's own mailbox.
- *The creator's side:* "Reports about your groups" shows when there is a report or when you
  created a group, with "Members of a group you created can report one of its messages to you.
  Each report names who sent it. Reports stay on this device until you dismiss them, and are never
  sent to any server." and, when empty, "No reports about your groups." Each report: "<person>:
  <reason label>", then "In <group> · reported by <reporter> · <date>", "Their note: ...", the
  items with their badge (or "No messages were included."), and the actions. The group's name is
  the one the creator's own list has, never the report's. On arrival: "<reporter> sent you a
  report about <person> in <group>. It is in Safety, under Reports about your groups." The count
  on the group is a small number after its name, titled "1 report about this group. See Reports
  about your groups in Safety." (or "N reports ..."), and opens Safety.
- *Kept or dropped:* kept only when addressed to me, about a group I hold AS ITS CREATOR (a
  group I only joined counts as not held), from a current member, and not about me.
- *The check:* found needs the object's own bytes to hash to the item's id (a server cannot move
  an id onto other bytes, even an identical message of the same person), a signature that checks,
  the group's id as its first reference, and the same sender, time and text.
- *Remove them from the group:* a three-second hold, "Remove <person> from "<group>"? They can come
  back only with a new invite ticket.", then a NEW GROUP KEY sealed to everyone but them (left
  out even while the server still lists them), then the signed remove. The key goes first so a key
  that cannot be made removes no one ("Could not remove <person> from <group>: a new group key
  could not be made."). Afterwards: "<person> was removed from <group>." and "Removed from the
  group." on the report; "They are not in the group now." when they already left. Block them shows
  "You have blocked them." once done; the report stays until Dismiss.

**As built (desktop app, 2026-10-10), matching the web's words.** Rules in `src/net/group_report.rs`,
the removal in `src/net/group_remove.rs`, the app glue in `src/engine/group_report.rs`, the dialog in
`src/gui/pages/chat/report_dialog.rs`, the Safety section and the count in
`src/gui/pages/safety_group_reports.rs`. The marker is held byte for byte to the web's by
`scripts/tests/fixtures/group-report-marker.json`, generated from `web/shared/group-report.js` and
read by both clients' tests. Where the desktop differs in form, not in words:
- *Checked off the frame:* a report that arrives waits in the encrypted DM store until its check
  (this server's group list, the group's messages and my keys, fetched on a worker thread) keeps it
  or drops it; one that arrives over a server the app is parked on waits in that server's store and
  is checked when that server is the active one. A group list that cannot be read uses the one the
  app last had, and with none at all the check is tried again later.
- *The group's rows carry their signed-object id* (`ChatMessage::group_object_id`), which is how a
  report names the message.
- *The admins' first line* keeps step D's desktop words ("... signed with your key."). The note's
  label reads "What the group's creator should know (optional)" or "What they should know
  (optional)" for Both.
- *Remove* asks inline: the confirmation sentence, then "Hold to confirm" (three seconds) and
  "Cancel", the labels the web's hold confirm uses. A new key the server refuses counts as one that
  could not be made. A removal the server refuses after the key went out says "Could not remove
  <person> from <group>: the server refused it."

## 10k. Files in private conversations are encrypted too (2026-10-10)

A file in a private conversation is only as private as the conversation if the FILE is encrypted,
not just the link to it.

**The rule:** anything sent into a DM or a P2P group, attached or pasted, is encrypted on the
device with a fresh AES-256-GCM key (the existing `encrypt_attachment` / `pqEncryptFile`),
uploaded as ciphertext with `encrypted=1`, and sent as the existing `[[hum:file:v1]]` marker
inside the DM's seal or the group's encrypted message. Public channels keep the plain upload
(public is public). No relay change: the encrypted upload mode exists.

**Receiving, both clients:** a marker in a DM or a group message is shown the same way: an image
(by its `mime`) is fetched, decrypted and shown inline, under the same click-to-load rule as any
picture from someone who is not a friend (and never shown while the protected setup hides
non-friends' pictures); anything else is a card with its name and size and a Save button that
decrypts on save. A marker whose download or decryption fails says "This file could not be
opened." and never shows the ciphertext.

On top of these: whose files and pictures a person takes at all
([files-showcase.md](files-showcase.md), "Files in messages": Accept files from, Show pictures
without asking from), and how the file is encrypted
([cryptography.md](../reference/cryptography.md), "Encrypted attachments").

**Tests:** `src/gui/pages/chat/attach_send_tests.rs`, `attach_view_tests.rs`,
`scripts/tests/private-files-web.test.js`.

## 10l. A pass counts as given only once the server took it (2026-10-10)

The relay can refuse a `dm_put` (its burst limit, a new account's slower refill, a reach
refusal). So an app may not record a pass as given, nor withdraw the one it replaces, on the strength
of having written it to the socket.

**Protocol (exact; relay and both clients build against it):**
- client to relay: a `dm_put` may carry `"ref": "<the client's id for this send, 1 to 64
  characters of [A-Za-z0-9_-]>"`. Optional; a `dm_put` without one is handled exactly as today.
- relay to the sender alone, for a recipient-addressed `dm_put` that carried a `ref`:
  `{"type":"dm_put_ok","ref":"<ref>"}` once it is stored in the mailbox, or
  `{"type":"dm_put_refused","ref":"<ref>","reason":"rate"|"reach"|"size"|"other"}` when it is not
  (the existing notices and `reach_refused` still go as today). The self-copy gets neither.
- Nothing else changes on the wire, and the relay stores no `ref`.

**Clients (native first, web mirrors):** every `dm_put` that changes friendship state (a new pass,
a re-issued pass, a contact request's pass) carries a `ref` and is held as pending until its
answer. Only `dm_put_ok` records the new pass as given; only then are the passes it replaces
withdrawn. `dm_put_refused`, or no answer within 30 seconds, records nothing and leaves the
friend owed a pass, so the next sweep tries again with the same intended `may` (the ticks are kept
apart from the record, so a refusal never resets a friend's ticks). The pacing stays as a
politeness, not as the guarantee.

**The rules both clients share:**
- The SELF-COPY of a pass put (to my own mailbox, which my other devices read) is sent only after
  the recipient copy's `dm_put_ok`, so my other devices never adopt a pass the server did not take
  (and withdraw the one the friend holds).
- A pass sent and never answered is kept as "perhaps given", across restarts, at most four per
  friend (desktop `passes_unanswered` in `src/net/dm_store.rs`, web `passesUnsure`): Unfollow and
  Block withdraw it, and so does the next pass the server does take, because the relay may have
  stored it after its answer was lost. Past four the oldest is withdrawn.
- One pass put per friend is in flight at a time.
- The `ref` is random (32 hex characters; web: "pass-" and 24), never the pass's serial, so the relay
  cannot match a put to a later withdrawal.
- **Consent taken back takes effect now.** A change that TAKES SOMETHING AWAY (an untick of Message,
  Call or Give) withdraws the passes allowing it, standing or unanswered, as soon as the new pass
  goes out, without waiting for its answer (`grants_beyond`, web `reachGrantsBeyond`); until the new
  pass is taken that friend gets what the person's settings allow strangers, and stays on the
  "People I choose" list. An added tick simply waits.
- A contact request the server did not take is not counted: the next message sends it again (10c,
  "Changed 2026-12-20").

On the desktop the message pump reaches the answers through `src/engine/put_answer.rs`, and the held
sends live in `src/net/put_answers.rs`.

**Tests:** `src/relay/handlers/dm_answer_tests.rs`, `src/engine/put_answer_tests.rs`,
`src/engine/put_answer_devices_tests.rs`, `src/engine/crossing_tests/put_answer_parity.rs`.

## 10m. Passes across my own devices (2026-10-10)

Rules both clients keep, found by reviews of 10l. Code cites them as R1 to R10.

**R1. A contact request counts as following only once the server took it** (`dm_put_ok`). Refused or
unanswered: not following, and the person's next message sends it again (10c, "Changed 2026-12-20").

**R2. Withdrawn by 10n N5:** every pass's self-copy waits for `dm_put_ok`. (It had let a change that
takes something away send its self-copy at once.)

**R3. A pass withdrawn by my other device is not replaced with the defaults.** When the server
confirms (`cert_revoked`) a serial this device holds as standing (or still waits on) but did not
withdraw itself, another of my devices withdrew it. This device drops it from its record, and if
that leaves the friend with no standing pass it marks them "changed on my other device": its sweep
sends that friend no pass on its own until an echo of a pass to them or a choice note about them
arrives (then the mark clears), or the person changes their ticks, follows or accepts them on this
device. Any pass of this device's still on its way to them is withdrawn too. The mark is kept across
restarts. The People I choose list keeps them, shown "(updating their pass)", with the ticks drawn
empty; a tick there gives exactly what is ticked and clears the mark. Fail safe: a friend left
without a pass falls to what the person's settings allow strangers; nothing withdrawn is ever given
back by a device that did not see the choice.

**R4. An untick always takes back what it unticked,** first, even when the standing pass already
matches the ticks.

**R5. An echo of a pass this device is withdrawing is ignored.**

**R6. One pass or request on its way per friend.** A second one while one waits is refused with "A
request or pass to them is still waiting for this server to answer. Try again in a moment."
(`reach::STILL_WAITING`), and Unfollow drops a send still waiting for its answer. A request that
goes by itself waits for the answer to what is on its way, then goes (10c, "Changed 2026-12-20").

**R7. A pass refused for "reach" is not resent on its own.** Two friends whose settings both say
Friends and who hold no pass from each other cannot give each other one: each pass is refused by the
other's setting. So a pass refused with reason `reach` is not sent again automatically for the rest
of the session, until their pass reaches us or the person follows, accepts, or changes ticks for
them. A sweep's pass never sends a contact request by itself: only the person's own Follow or
message does.

**R8. Group membership in the app's own checks is the server's call.** An app's own list of groups
goes stale. Under "Friends and people in my groups" the app treats someone the server
let through as sharing a group; the server checks group membership against its own records. The
other audiences are unchanged.

**R9. A blocked player's name is not in the game's HUD either** (the "N here: ..." list, desktop),
like their figure and nameplate. Doors still open for them: they still stand there.

**R10. The scratch pad stays on this device.**
- No typing indicator is sent while the scratch pad is open.
- Both apps keep its entries in the encrypted DM store, newest 500 (10n N8). A file's marker there is
  the only copy of its key.
- Web: the rows a /command writes are private rows too; the send-time check counts the scratch pad
  as a private view; a reply made there is kept on the note as a quote and the reply bar clears.
- Web labels say a note stays in this browser and a file is stored encrypted, with its key kept only
  here.

**The server is never asked for a DM's history by room.** The desktop asks `/api/messages` only for a
server's own rooms (`net_route::history_channel`), and the web never asks for the scratch pad, so who
a person talks to is not in the server's request log.

## 10n. The choice for each friend syncs as its own note (2026-10-10)

**Why.** When every device rebuilt the ticks from echoes of passes, a choice made on one was lost or
reversed on another, because echoes arrive late, out of order, or never. The house pattern for
something a person keeps on several devices was the block list's of that time: a signed note to their
own mailbox, applied once (the block list itself is a sealed copy on every server since 2026-12-24,
10d, because a note is gone after 30 days). The choice for each friend is such a note, and the passes follow the choice.

**Wire (exact; both clients build the same bytes).** A DM from me to me, with the ordinary signed
inner (`hum/dm/v2`), whose text is exactly `[[hum:choice:v1]]<friend key>/<may>`: the friend's
identity key (lower-case hex, as everywhere), a `/`, and the canonical `may` (the pass's own words,
sorted and comma-joined; `invite` alone when nothing is ticked). The inner `ts` is when the choice
was made. Constant `CTL_CHOICE` beside `CTL_BLOCK` (native `src/net/dm_pq.rs`, web `crypto.js`). A
text that starts with the marker is never shown as a message, readable or not. Test vector both
clients hold: friend `ab12`, may `give,invite,message,voice_message` gives
`[[hum:choice:v1]]ab12/give,invite,message,voice_message`; `[[hum:choice:v1]]ab12/` and
`[[hum:choice:v1]]/message` and `[[hum:choice:v1]]ab 12/message` and a may word outside the pass's
five are not usable notes.

**N1. Making a choice.** A tick changed on this device sets that friend's choice to {may, at = now}
and sends the note to my own mailbox on every connected server. With none connected it waits (one
per friend; a newer one replaces an older), kept across restarts, and goes on the next connection
BEFORE that friend's withdrawals and passes.

**N2. Receiving a choice.** A note from me about a friend is applied once (by its signature, as block
notes are). It replaces the stored choice only if its `at` is newer; at an equal `at` the larger
`may` text (plain string order) wins, so every device lands on the same choice. An older note
changes nothing. A note about someone I blocked is ignored. A choice note from anyone else is dropped
unread.

**N3. Unfollow and Block clear the choice** (a friendship begun again starts from the defaults).
Unfollow clears it as of its own signed time, so a choice made later on another device still wins;
Block clears it regardless. An Unfollow made with no server connected waits (both its copies, to them
and to my mailbox) and goes on the next connection, like a note. So does a follow (since BUG-757): one of
the two waits for each person, the last word, and a follow or Unfollow of mine from before it, read in the
mailbox meanwhile, changes nothing.

**N4. Passes follow the choice, on every device.**
- Whenever the choice for a friend changes (made here, or received), every pass of mine to them,
  on record or on its way, that grants beyond the choice (`grants_beyond` / `reachGrantsBeyond`) is
  withdrawn at once.
- An echo of my own pass is recorded as standing, unless it grants beyond the current choice (then
  it is withdrawn at once) or this device is already withdrawing it (10m R5). An echo never changes
  the choice and never withdraws another pass.
- The sweep sends a pass carrying the choice to a friend who holds no pass carrying it and has none
  on its way (except a friend marked under N6). With no choice stored, the choice is the defaults.

**N5. Every pass's self-copy is held until `dm_put_ok`** (it withdrew 10m R2): the choice
travels in its own note, so an early self-copy has no work left to do, and it was the source of
other devices recording passes the server had refused.

**N6. 10m R3 stays,** and a marked person who is no longer a mutual follow is not listed.

**N7. On connect, the sweep waits for the mailbox.** It runs only once the mailbox fetch has been
read and applied, so a device that was offline learns my notes before it sends anything.

**N8. The web scratch pad lives in the encrypted DM store** (per identity and server, newest
500), as the desktop's does.

**N9. Web Unfollow drops a waiting contact request too** (10m R6).

**Settled while building:** choices survive a change of server identity (only passes and marks are
cleared); a tick always succeeds once the store is loaded (offline, or with the friend's key not yet
known), the note and pass following when they can; applied notes are remembered as 128-bit hashes
(desktop: newest 4,096); a received note withdraws what goes beyond it at once and leaves the new
pass to the next sweep, so two devices do not mint for the same change at once; the web handles
sealed mail one item at a time in arrival order, and block notes sent late keep the time they were
made.

**Known limits:** if a server never sends the last mailbox page, no sweep runs on that connection
until it reconnects; a parked server that redials does not fetch its mailbox again; and the relay's
ceiling on withdrawals (5.3).

**Code:** `CTL_CHOICE` in `src/net/dm_pq.rs`, `src/net/choice.rs` (the note's text and parse),
`src/engine/choice.rs` (make, queue, flush, apply), the stored `choices` {may, at} in
`src/net/dm_store.rs`, `follow_choice` and `withdraw_beyond_choice` in `src/engine/dm.rs`. Web:
`CTL_CHOICE` and the note's builder, reader and tie rule in `web/shared/friend-pass.js`,
`passChoice` in `chat-dm-store.js`, `makeFriendChoice`, `ingestChoiceNote` and `applyChoiceToPasses`
in `chat-social.js`. **Tests:** `src/engine/choice_tests.rs`, `scripts/tests/choice-web.test.js`.

## 10o. What each device does with the mailbox they share (2026-10-10)

Rules both clients keep, from a review of the two halves of 10n side by side.

**O1. A device's own mailbox pages (server and both clients).** Every device signed in as a person
receives every `dm_batch` page (they share one mailbox), and both apps counted any last page as
"my mailbox was read" (10n N7), and moved their read position on any page and on any live DM. So
one device's fetch could start another's sweep before that device had read its own mail, and with a
backlog over one page, a live DM moved the position past rows never read (choice notes included).
Wire, exact: a `dm_fetch` may carry `"ref"` (1 to 64 characters of `[A-Za-z0-9_-]`, random per
fetch, never reused), and the relay echoes it on that fetch's `dm_batch` as `"ref"` (absent when
the fetch had none or an invalid one; `src/relay/handlers/msg_handlers.rs` `handle_dm_fetch`). A
client sends a fresh ref with every fetch, ignores a page carrying another ref entirely (its own
fetch brings the same rows), counts its mailbox as read only on the last page (`done`) carrying its
own ref, and pages from the last id of its own previous page. While its own fetch is unfinished, a
live DM (`dm_new`) is handled as usual but does not move the read position. After it, a live DM
moves the read position only when its number is the very next one (2026-12-08, docs/BUGS.md
BUG-466: a socket that falls behind the relay's broadcast channel skips live DMs, and moving to
N+1 lost a skipped N for good); one past that is handled as usual and the client fetches again from
its read position with a fresh ref, moving nothing on live DMs until that fetch's last page. The
first DM of a day starts at the day's base, so it costs one such fetch. And the relay tells a
socket that fell behind (`{"type":"resync"}`, that socket alone): the client fetches again from its
read position the same way (a fetch still waiting is replaced, its page then foreign), which covers
a skipped last DM and a skipped page, and counts every put still waiting for its answer as
unanswered, as 30 seconds of silence would (10l).

**O2. A sweep gives a pass only to a mutual follow or someone already holding one of my passes.** A
pass sent and never answered does not make anyone owed a new one, so a contact request that timed
out is not followed by an ordinary pass to someone I do not follow.

**O3. A queued Unfollow is dropped, not sent, when by the time it would go I follow them again or
have blocked them** (the desktop's rule): checked when the queue is flushed, and the queued Unfollow
is cleared by the echo of my own later follow and by Block. A queued follow the same way, when I no
longer follow them (since BUG-757).

**O4. A queued choice note is dropped when Block clears the choice.**

**O5. Queued choice notes go before any withdrawal:** every path that sends withdrawals flushes
waiting choice notes first (desktop `send_pending_withdrawals` is reached from a note's arrival, an
echo, `cert_revoked` and Block).

**O6. A cleared choice compares as the empty `may` on both** (smallest), so at an
exactly equal time every note beats a clear the same way on both.

**O7. Two smaller alignments:** a note about someone I blocked is not recorded as seen (so after an
Unblock a redelivered note could still apply); the echo of my own contact request sets following
only if its pass is not being withdrawn (10m R5).

**Code:** `DmFetch.fetch_ref` / `DmBatch.fetch_ref` (`src/relay/relay.rs`), echoed by
`handle_dm_fetch` when valid. Desktop: `src/net/mailbox_fetch.rs` (each connection's own fetch: its
ref and its paging position) and `src/engine/mailbox.rs` (`begin_fetch`, `on_batch`, `on_new`), the
parked servers in `engine/bg_connections.rs`, one `MailboxFetch` per connection that survives park
and unpark and is reset by every new socket. Web: `sendDmFetch` and the ref check in `handleDmBatch`
(`app.js`). Both: a page with no ref is not this device's either; "read" is set only after its own
last page's rows were applied; a page from an old socket, read after a new one opened, neither pages
on nor counts; a non-final page that does not advance stops the fetch rather than asking again
forever.

## 10p. Each person chooses how their calls connect (2026-10-22)

The operator asked, verbatim: "Is it possible to support multiple forms? Like, what if someone is
okay using google servers? How would our server's voice chats have to accommodate the multiple
forms?" He then directed this design: a setting per person, on both apps, safe by default, each
person's choice governing only their own address. A direct path still forms only when both offered a
direct address (ICE needs an address on each side), and a public STUN server is an explicit third
opt-in.

| Mode (saved id) | What this device offers the other side | Who sees this person's address |
|---|---|---|
| Private (`private`, the default) | The forwarder's relayed address only (10f, unchanged) | The server, which sees it already |
| Direct (`direct`) | Its host address, its server-reflexive address from the server's own STUN responder, and the relayed address | Also the people in the call |
| Direct, also asking a public service (`direct_public_stun`) | As Direct; the public STUN server the person picks (`data/net/call_connection.json`) is asked as well | Also that service |

**Mixing.** A Private person offers only their relayed address, so with a Direct person the only
pair that can work is relayed to relayed, through the forwarder, which carries only traffic between
its own allocations of one room or call. The Direct person's attempts toward the Private person's
relayed address go to a port the server never binds and are dropped. Two Direct people connect
device to device where their networks allow it, with the relay still offered as the fallback. A
voice room is a mesh of such pairs, each pair settling the same way.

**The server.** Nothing new: the STUN responder already answers on the forwarder's UDP port
(`TURN_PORT`, 3478; `src/relay/call_forwarder.rs`), and `/api/turn-credentials` and every
`call_credentials` reply already name it. A Direct person still asks for credentials and gets an
allocation, so they can reach Private people. Opening the one port is the operator's call
(`docs/admin/call-forwarder.md`).

**When the server cannot relay** (no credentials, or the forwarder never answers): a Private call
says 10f's sentence and connects nothing, as before. A Direct call connects device to device where
it can, and the person is told once: "This server cannot carry calls yet, so this one connects
device to device where your networks allow it. The people in it can see your network address."
The website says it when no credentials came, or when the server gave no address and the call still does not work 3
seconds after the search for addresses ended (BUG-683).

**The protected setup** is always Private (7.4: "Hide my address" is on and cannot be turned off).

**Where.** Words and the public list: `data/net/call_connection.json`, read by both apps. Desktop:
`src/net/call_connection.rs` (the modes, `effective`, the public hosts), `src/net/webrtc.rs`
(`voice_plan`, `add_direct_candidates`, `relay_ready_for_direct`: a Direct voice connection is made
at once and its relayed address trickled when it comes; `PeerConn::hides_address` keeps a Private
connection relay only and never gives it the server-reflexive address), `src/engine/call_relay.rs`
(hands the mode over every frame), `src/gui/pages/settings/calls.rs` (Settings > Privacy), kept in
`AppConfig.call_connection` and `call_public_stun`. Web: `web/shared/call-connection.js`,
`web/chat/chat-voice-rooms.js` (`callRtcConfig`) and `chat-voice-calls.js`, `chat-privacy.js`
(Settings > Safety), kept in localStorage `hos_call_connection` and `hos_call_public_stun`.

**Tests:** desktop `src/net/webrtc_call_mode_tests.rs` and `src/net/call_connection.rs`; web
`scripts/tests/calls-through-server.test.js`, items 7 to 12.

**Not built:** a choice per call (it is per person and device); IPv6 host candidates on the
desktop app (its socket is IPv4).

## 10q. Your settings for one person (2026-11-03)

The choices a person makes about ONE other person (their Message, Call and Give ticks from 10c-ii
and 10n, the always-allow list, notifications and files from them, their conversation's mute)
now meet on that person's profile card, in "Your settings for <name>", apart from Report, Block
and the moderation tools. The design, the whole list and its rungs are their own document:
`docs/design/per-person-controls.md`. Nothing in this design changes: the ticks still re-issue
the pass (`set_tick`, the protected setup's PIN included), and no new control puts a social edge
on any server.

## 11. The documents that follow this one

A change here is a change in each of these, in the same commit:

- [conformance_gaps.md](../accord/conformance_gaps.md) (what the software does for the Accord's
  words on contact and consent), then `node scripts/build-library.js`;
- [handling_conflict.md](../user/skills/handling_conflict.md), the Library's page that tells a person
  how to use these tools, and [privacy.md](../user/privacy.md);
- [cryptography.md](../reference/cryptography.md), whenever a signed or keyed format changes;
- `docs/FEATURES.md`, the Safety entry.

## Earlier documents this replaces

Deleted 2026-12-19 in the docs condense pass (CLAUDE.md, Keep It Stupid Simple); each can still be
read from git at the commit named, for example `git show 1555bff85:docs/design/report-system.md`.

- `report-system.md` (at 1555bff85): the first design of the chat's Report button across direct
  messages, groups and servers, before sections 8 and 10e here replaced it (reports by key, signed,
  kept 90 days after a decision).
