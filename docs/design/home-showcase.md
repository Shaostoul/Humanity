# The home showcase: a copy of a home that others can walk through

> **Checked against the code 2026-12-25.** Rungs 1 and 2 of section 5 are built: the copy, and walking through one on your own
> computer. Nothing is sent yet.
>
> Code: `crates/humanity-systems/src/home_copy.rs` (the copy and what may be in it), `src/engine/home_look.rs` (walking
> through one), `src/gui/home_look.rs` (the card on the Your home page). Data: `data/homes/example.ron`.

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
- a lock's code: every door in a copy is open and has no lock;
- a screen that shows anything but one of the app's own pages. An address, a camera or a video could tell on the owner, and
  would have the visitor's computer call an address the owner chose.

The copy is **built from this list**, never made by taking things out of a save, so a field that a save gains later stays out
by itself. After that, one last look goes over the whole copy at once: every word in it has to be a name that the game's own
files give (`home_copy/words.rs`). A home with a word nobody planned for is refused, not shown.

## 3. A copy somebody else made

It is data, never a program, and it names no file and no address. The same tidying runs again on the visitor's computer, so a
copy made by hand gets no further than one made by the game. It is refused in plain words when it is larger than 2 MB, holds
more than 4,000 machines or a number no home has, or is damaged. A machine, a light or a finish from a mod is left out.

## 4. Walking through one

The copy stands in the world in place of your own home. It is a save of its own (`SaveSlot::Shown`) that is never written:
your own home is saved first and waits, and nothing you do in the copy is kept. You arrive with empty hands. H (a row in
`data/keybinds.toml`) takes you back to where you stood, and so does Go back on the Your home page. While you look around you
are alone: you leave the server's shared world and join it again when you are back.

The **example home** is the homestead a new person starts with, with every bed and tower planted. What grows in it is
`data/homes/example.ron`.

## 5. The rungs

1. **The copy** and the tests that read it for anything of a person's. Built 2026-12-25.
2. **Walking through one** on your own computer: your own, or the example. Built 2026-12-25.
3. **By itself beside a town hall**: no other homes around it, the visitor's own town hall next to it, one person standing by
   for size. Today it stands on the first plot of its kind, with the ring around it.
4. **Posting it**: a preview, a picture the game takes, closed doors for the rooms the person leaves out, and only then Post.
   A card in the #showcase channel with Walk through. Before that lands, a rig posts and opens a made-up home between two
   players, and damaged copies are tried on it by the thousand.
   The copy is an item on the Files page, of a fifth kind, "home", and the message that holds its address shows as the
   Files page's card (`src/gui/pages/files/chat_card.rs`, `web/chat/chat-files-card.js`). What follows from that:
   - a card is drawn only for an item of the server the reader is on. #showcase is shared with linked servers, and there
     the message is a plain link, so Walk through shows only where the home was posted;
   - anybody reads #showcase, visitors without an account too. A home that only members may open says nothing to them, so
     the choice of who sees it says that;
   - the message goes when the room's keep time is up, and the item on the Files page stays. Taking a home back (rung 5)
     removes the item, not only the message.
5. **Taking it back**: from the same place on the Your home page, and the card then says so.

## 6. How it is held

- `home_copy/tests.rs`: every text a home can hold is replaced by a person's words, one at a time, and never reaches the copy;
  the same home makes the same copy to the byte whoever has it, whenever it was planted; a copy made by hand is tidied or
  refused.
- `src/engine/home_look_tests.rs`: the example stands whole on the ship; nothing done in a copy is written; you come back to
  your own world as you left it; the same home on two plots makes the same copy.
