# The home showcase: a copy of a home that others can walk through

> **Checked against the code 2026-12-25.** Rungs 1 to 5 of section 5 are built: the copy, walking through one, and posting it
> as a card in #showcase that others walk through.
>
> Code: `crates/humanity-systems/src/home_copy.rs` (the copy and what may be in it; `home_copy/shut.rs`,
> the rooms left out), `src/engine/home_look.rs` (walking
> through one, and its picture), `src/gui/home_look.rs` (the card on the Home page, and Walk through on a posted one),
> `src/relay/upload_rules.rs` (what the server takes). Data: `data/homes/example.ron`, `data/files/kinds.json`.

## 1. What it is

A person shows their home to others without ever opening it. They make a **copy** of it as it is now; the others walk through
the copy, each by themselves. The real home stays theirs: nobody comes in, and nothing a visitor does in the copy reaches it.

The operator, 2026-12-24: "Showcase we'll do my house as the first example so we can test the feature." and, on what it is
like: "What if the home showcase is the home by itself with no other homes on the ring in a spot next to a
default/configurable theme town hall. That way users can see a size comparison."

## 2. What is in a copy

The house, its machines and what grows there. Nothing else, and never:

- who lives there: the name, the account, the key;
- where it is: the number, the plot, the ring, the village, the neighbors, the server;
- what the person has: their backpack, their cupboards, what they paid;
- any word they typed: the name of a room or a floor, a machine's own id;
- a lock's code: every door in a copy is open and has no lock, but for the rooms the owner leaves out;
- anything of a room the owner leaves out: its door is there, closed, and behind it there is nothing to find. A copy of the
  same home with that room empty is the same to the byte;
- a screen that shows anything but one of the app's own pages. An address, a camera or a video could tell on the owner, and
  would have the visitor's computer call an address the owner chose.

The copy is **built from this list**, never made by taking things out of a save, so a field that a save gains later stays out
by itself. After that, one last look goes over the whole copy at once: every word in it has to be a name that the game's own
files give (`home_copy/words.rs`). A home with a word nobody planned for is refused, not shown.

## 3. A copy somebody else made

It is data, never a program, and it names no file and no address. The same tidying runs again on the visitor's computer, so a
copy made by hand gets no further than one made by the game. The server reads it by the same rules and stores what it read,
written anew, so what it hands out is never the bytes somebody sent. It is refused in plain words when it is larger than 2 MB, holds
more than 4,000 machines or a number no home has, or is damaged. A machine, a light or a finish from a mod is left out.

## 4. Walking through one

The copy stands in the world in place of your own home. It is a save of its own (`SaveSlot::Shown`) that is never written:
your own home is saved first and waits, and nothing you do in the copy is kept. You arrive with empty hands. H (a row in
`data/keybinds.toml`) takes you back to where you stood, and so does Go back on the Home page. While you look around you
are alone: you leave the server's shared world and join it again when you are back. What is still on its way to you as the
copy opens (what a wall you took down was made of, what a build that never went had taken) is not given back into the copy,
where it would be lost: it waits, and comes back once your own home stands again (`HomeLook::away`, read by
`src/engine/shared_build.rs`). Its garden and its machines say nothing on their own: "15 of your beds are flowering" is about
somebody else's beds (`GuiState::world_notice`).

The **example home** is the homestead a new person starts with, with every bed and tower planted. What grows in it is
`data/homes/example.ron`.

**Walk through it** on Home plans (2027-01-01, `walk_plan` in `src/gui/home_look.rs`) opens the same way any of the five houses of
`data/homes/plans.json`: the example's planted household moved into that house (`moved` in `src/engine/home_look.rs`, the same move
that "How your house looks" makes), standing in the garden its picture shows. Pressed before the world is there, it goes in first
and opens the copy once the world stands.

## 5. The rungs

1. **The copy** and the tests that read it for anything of a person's. Built 2026-12-25.
2. **Walking through one** on your own computer: your own, or the example. Built 2026-12-25.
3. **By itself beside a town hall**. Built 2026-12-25: it stands on the first plot of its kind, at the visitor's own town
   centre, and no other home stands on the ring, near or far. The floor, the streets, the parks and the town hall are the
   visitor's own ship's, so the hall beside it says how large it is.
4. **Posting it**. Built 2026-12-25: from inside the copy, "Put it in #showcase"
   takes a picture from where they stand (every screen in the home is dark for it, since a screen shows the pages of whoever
   stands there) and opens the Files page's own form with the copy and the picture. Both wait in the person's own folder
   (`posted-homes`, beside their messages), never in the game's data folder, and go a day after no upload needs them. The preview is the copy itself: they are
   standing in it. Nothing is sent before they send the form. Which
   rooms are left out is chosen before the copy is made: every room with a door and a roof, but the one visitors arrive in.
   The copy is an item on the Files page, of a fifth kind, "home", and the message that holds its address shows as the
   Files page's card (`src/gui/pages/files/chat_card.rs`, `web/chat/chat-files-card.js`). What follows from that:
   - a card is drawn only for an item of the server the reader is on. #showcase is shared with linked servers, and there
     the message is a plain link, so Walk through shows only where the home was posted;
   - anybody reads #showcase, visitors without an account too. A home that only members may open says nothing to them, so
     the choice of who sees it says that;
   - the message goes when the room's keep time is up, and the item on the Files page stays. Taking a home back (rung 5)
     removes the item, not only the message.
   - everybody in the room can open the copy, somebody the owner has blocked too: the words beside the button say so. The
     post itself is left to what blocking does in any room;
   - **under the protected setup no copy of a home leaves the device**, as it gives no household permit: the button is not
     there, and the Files page's form, a file added to an item, an upload begun before and the chat's Attach refuse the file
     (`gui/home_look.rs` `stays_here`). Refused outright: the PIN doesn't let it through.
5. **Taking it back**. Built 2026-12-25: "Homes you posted", in the same place on the Home page, opens the Files page on
   the person's own homes, each with its Remove. The card in the chat then says the home isn't there.

## 6. How it is held

- `home_copy/tests.rs`: every text a home can hold is replaced by a person's words, one at a time, and never reaches the copy;
  the same home makes the same copy to the byte whoever has it, whenever it was planted; a copy made by hand is tidied or
  refused.
- `src/engine/home_look_tests.rs`: the example stands whole on the ship; nothing done in a copy is written; you come back to
  your own world as you left it; the same home on two plots makes the same copy; the picture waits for dark screens, and the
  form opens with nothing sent. `src/engine/shared_build_tests.rs`
  `nothing_is_given_back_while_a_copy_of_a_home_is_looked_round`.
- The protected setup: `no_copy_of_a_home_leaves_a_protected_device` (the Files page) and
  `attach_sends_no_copy_of_a_home_from_a_protected_device` (the chat).
- `src/gui/pages/files/relay_round5_tests.rs` `a_home_one_player_posts_is_walked_through_by_another`: over the server's own
  routes, with one player's app posting and another's fetching. `src/relay/upload_rules_tests.rs` and `home_copy/tests.rs`
  try damaged copies, 4,000 of them, on what the server and the game read with.

## 7. One copy for two uses

A home's guests ("who may come in", planned by the homestead session) need the same thing: a copy of the home as it stands,
built from a list of what may go in. `HomeCopy` is that copy for both, so there is never a second format.

- **Which rooms are closed is one list per home**, whatever a visitor comes to see: the bathrooms and bedrooms to begin with
  (`access: "private"` in data/rooms.ron), then as the owner ticks them on the Home page. It is saved with the home
  (`WorldSave.closed_to_visitors`, read through `home_copy::closed_rooms`). The example home has nothing closed.
- **Shut rooms** are built (`HomeCopy::but_for`): a shut room's door is there, and its walls inside, furniture, machines and
  plants are not in the copy at all, nor is what stands past the line round the plot, where such a room goes on past it (a
  room shared with the home behind). Nothing left in it speaks of them either: a cable, a pipe, a plant or a place for a
  piece goes with the machine it belongs to, even where that machine has a name of the game's own.
- **The animals** are the ones every homestead starts with, standing where the home has a place for them. How many the
  owner has left is not in the copy: it would tell strangers which of them died.

A guest's copy may leave its name empty, and is packed and sealed for the people it is for; a posted one is for anybody.
