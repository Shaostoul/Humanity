# Names in the shared world: who sees yours

Built 2026-12-25. The operator, 2026-12-23: "Yeah, people can be anonymous by default."

Code: `src/relay/handlers/names_shown.rs` (who is told), `src/relay/handlers/reach.rs` (the choice), `crates/humanity-core/src/person.rs`
(what is sent), `src/engine/block.rs` and `src/net/block_list.rs` (blocking without a name), `src/engine/report.rs` and
`src/relay/handlers/reports.rs` (reporting without a name), `src/gui/pages/safety.rs` and `web/chat/chat-privacy.js` (the choice on
screen). Checked against the code 2026-12-28.

## 1. The choice

"Your name in the world" is one row of Safety > Who can reach me, in the app and on the website:

| Choice | Who sees your name |
|---|---|
| Nobody | nobody, your friends included |
| Friends (until you choose) | whoever holds a friendship pass from you |
| Anyone | everybody |

It is the `name` kind of the same setting as messages and calls (`reach_set`), kept by each server for itself. The two other audiences,
"People I choose" and "Friends and people in my groups", are not offered for it: the server refuses them.

Whoever may not see your name sees a figure with nothing over its head. Where a sentence needs a word for you it is "Somebody".

It holds wherever the world speaks of a person: over the head; in the list of who is here (which counts the nameless: "3 here: Ada
and 2 others"); in what is held out, put down, borrowed or given back; at the knock on a door; and in the list of who is in a home. A
picture from a ship's camera holds no names at all. Chat is as it was: whoever writes there does so under their name.

## 2. The server decides, so no changed game can read it

Whoever may not see a name is not sent it, nor the key, because the list of members has every name beside its key. What is sent of a
person is a `Person`: `{ "who", "name", "key" }`, the last two only to whoever may know them. Of somebody who comes into view the key, 3,904
letters, is left out, and `is` stands in its place: their short id in the list of members and the first 8 letters of the key. The
game asks for the whole key by it when it needs one (`src/engine/whose_key.rs`, [flood-defense.md](flood-defense.md) section 21).

**`who` is a code** for that person, made from the two people and a secret of the server's (keyed BLAKE3, 16 bytes;
[cryptography.md](../reference/cryptography.md)):

- it is the same tomorrow, so somebody blocked by it stays blocked, on every device of whoever blocked them;
- it is another one for everybody else, so two people cannot put together what each of them knows;
- nobody can work it out from a key, so it does not say whose it is.

Everything one game asks for about another person it asks by this code, whether it knows the name or not. So what the server answers
gives nothing away either.

**Who your friends are.** The server keeps no list of them. After each welcome a game shows the passes it holds (as it does to open
friends' homes); while that person is in the world the server keeps in memory whose they were. A pass taken back hides the name again
at once. So does a changed choice.

**Who says it.** Who comes into view is said by the crowd's beats (`src/relay/crowd/beat.rs`), for each pair of people and while nobody holds
the world's lock. So what the server knows of names has a lock of its own, held for a moment only. When what somebody may know has
changed, the next beat tells them anew of the people it is about.

## 3. Blocking and reporting somebody without a name

Face them, press E (the Use key) and use the two buttons on their card. (Checked against the code 2027-01-02: the card stands beside the
person and opens with who they are and four things to do: say hello, give something, block, report.)

- **Block** puts the code on your list of blocked people, and the key too if you know it. The first time your game learns that a code and a
  key are one person, because they showed you their name, what you did last with either holds for both. The list under Safety shows one line
  for them, and Unblock lifts both.
- **Report** sends the server the code. It knows whose it is, writes the report down with the person's key, and adds a first line of
  evidence of its own that says it was in the world. So the admins see who it was. Whoever reported is not told: the report they can
  see again names nobody they did not know.
- **A visitor** ([flood-defense.md](flood-defense.md) section 15) is said to be one to everybody who sees them, whether the name is shown or
  not. A moderator's buttons on their card (mute, send out, keep out) send the code too, so they work on somebody without a name.

## 4. What this does not hide

- **How you look.** Your figure goes to everybody who sees you. The words under the choice say so.
- **When you came.** Whoever watches the list of who is online beside the world may guess who just came in. Showing whether you are online is a
  choice of its own.
- **From the server's owner.** The server knows who is in its world.
- **A block made only in chat** cannot hold in the world until you know that it is the same person: until then they are "Somebody" there, and you
  block them by pointing. If the server matched the two for you, blocking everybody on the list one by one would tell a changed game who each
  figure is. Gifts are for friends until you choose otherwise, so such a person cannot hold anything out to you. The words under the
  list of blocked people say this too.

## 5. Tests

`names_shown_tests.rs` and the tests of giving, lending, lying things, homes and reports on the server; `sync.rs`, `net_route.rs`, `block.rs`,
`block_list_tests.rs`, `report.rs`, `person_card_tests.rs`, `home_door_tests.rs` and `household_tests.rs` in the app;
`scripts/tests/reach-web.test.js`, `block-web.test.js` and `protected-web.test.js` for the website.
