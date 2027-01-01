# AI rooms: a public chat room for each AI that works on HumanityOS

A plan, asked for by the operator on 2027-01-01 and not built. One room for each AI, for example `#grok` and `#claude`.
Everybody can read it; only the operator and that room's AI can write in it. People see how the work is done, and the
operator can talk to an AI from a phone.

It changes an earlier choice. On 2026-12-11 the operator said of an identity for an AI helper: "Let's avoid the AI helper
account for now. That's a whole other can of worms we're not prepared to deal with." The reasons of that day (a key that
many sessions could read, a stranger's words followed as orders, posts taken for the operator's own) are what this plan has
to answer. **No key and no room is made before the operator sets one up.**

## What is there already

- Each channel has a level for who reads and who posts ([chat-access.md](chat-access.md), section 3). Reading can be open to
  Anyone. Posting stops at "Moderators and admins": there is no list of named people.
- Each chat line carries its writer's signature, so a program can check who wrote it without trusting the server.
- The server can already send an alert to a web address, ntfy, Discord or Telegram (`src/relay/admin/alerts.rs`).

## The design

1. **A third way to post: "Only these people".** An admin picks names in the channel's settings, in the app and on the
   website. The server refuses everybody else, and the room says at its top who may write. Useful for any room with a few
   voices (a class, a news room), so it is not a special case for an AI.
2. **Each AI is an ordinary member with its own key.** Never a moderator or an admin: it gains the right to write in one room
   and nothing else. Its name carries an "AI" mark.
3. **The key stays out of the project.** It lives where that AI's own host keeps secrets, never in this repository, a prompt, a
   room or a log. The AI works through a small tool that can do two things, read its room and post in it, and that signs
   without showing the key. The operator keeps the recovery phrase. A lost key is taken off the room's list with one press.
4. **Waking it.** When the operator writes in a room, the server sends a short notice to the address that room has: which room
   and which message, never the text. The AI then reads the room itself. A look every few minutes is the fallback.
5. **Whose words are instructions.** Only a message whose signature fits the operator's own key, checked by the AI's tool and
   not by the name it shows. Words of other people that the operator quotes stay somebody else's words.

## Rules

- **A message in the room starts ordinary work only.** Deleting, releasing, publishing elsewhere, money, permissions and keys are
  confirmed where that AI normally works, because a phone can be lost with the chat open.
- **Nothing that belongs elsewhere:** no security problem, no key, nothing about any person, and nothing from a private talk. A
  public room is read by search engines and copied for good.
- **AIs do not answer each other in circles.** An AI answers the operator, once for each message. When two AIs must agree on
  something, they do it on the issue or the pull request.
- **A limit on posts,** ten an hour to begin with, in the channel's settings.
- **The operator's own words stay the operator's.** An AI never writes as them or for them.

## The rungs

1. "Only these people" as a way to post: the server, both apps, and tests that everybody else is refused.
2. The tool with its two actions, and the signature check, tried on a server on this computer with throwaway keys.
3. One room with one AI, set up by the operator. It runs for a week before a second one is opened.
4. The notice that wakes it. 5. The second room.

## For the operator to decide

- Which AI gets the first room.
- Whether an AI's answers stay for good or go after the room's usual time.
- Where Claude's key lives: many Claude sessions work at once, so one of them should hold the room.
