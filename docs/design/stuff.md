# Stuff: what you own, and where it is

Status: **rung 1 built 2026-12-10** (the page, the category, the encrypted list on the device, the
website's twin). The rest of this document is the whole plan; each rung is a piece of it.

## 1. The operator's words (2026-12-10)

He asked, while reworking the menu for people with low tech skills:

> What if we use stuff and things as pages? What if they were two separate categories of things,
> what would they represent? What would go in the stuff page that doesn't fit in the things page
> and vice versa.

The answer he was given: the clean split is "Stuff = what you have, Things = what you have going on",
but the two words are near-synonyms, so a person cannot guess which button holds a page (the reason
the old Reality / Sim / Tools menu died, docs/design/navigation.md section 2.4: "The categories were
kinds, not things"); "Things" would have no page of its own (a landing page of cards, removed in
v0.196); and the pair does not survive translation (Spanish says "cosas" for both). Keep Stuff, drop
Things: Stuff names the real-possessions page docs/design/two-realities.md already planned, and a
category holding Files, Wallet and Market. Asked "Should Stuff become the name of the possessions
page and a menu category holding Files, Wallet and Market?", he answered:

> Yes, use Stuff

## 2. What it is

**Stuff is everything you have.** The category's page is your real possessions: each thing you
own, how many, where it is kept ("garage, shelf 3"), whether it lasts or runs out, who has it if you
lent it, and notes. Its row holds the rest of what you have:

| In Stuff's row | Was under | Why it belongs |
|---|---|---|
| Files | Chat | Your digital things (it never fit Chat: a file is something you keep, not a conversation) |
| Wallet | Life | Your money |
| Market | Life | Getting and giving stuff: buying, selling, trading |

Life keeps Profile, Tasks and Maps (and its own Home page). The top row is now nine: Humanity, Play,
Chat, Life, **Stuff**, Apps, Library, Dev, Settings. Stuff's colour is cardboard tan
(`nav_cat_stuff`, `#C8955E`), unlike every other category; its icon is a box (the game Inventory
keeps the bag).

**It is the real side of the game's Inventory** (docs/design/two-realities.md): the game's backpack
is reached from inside the world; Stuff is your actual garage, always real, with no toggle. The two
share UI ideas and teach each other (a game player learns to keep a list; the list teaches what a
homestead needs), never data.

### The words

- **Stuff**, never "possessions", "inventory" or "belongings" on screen: the word everyone already
  says ("my stuff"). The page's heading is "Your stuff".
- **Lasts / Runs out**, never "durable" and "consumable": the plain test a person applies. The
  grammar behind it (a countable thing against an amount of something) is why the split is real, and
  it drives different care later (rungs 4 and 7).
- **Lent to**, a person's name in their own words. Never "borrower" on screen.
- "Thing" appears only in sentences ("3 things", "Delete this thing?"), never as a button or a page.

## 3. Privacy: safe by default

A list of what someone owns and where each thing is kept is a map for a thief, and who borrowed
what says who they know. So the list is **the person's own and never sent**: encrypted on the
device under a key from their seed, the way their own tasks and their organisations are kept.

- Desktop: `<data folder>/stuff/<hash>.stuff`, AES-256-GCM (a fresh random 96-bit nonce per save)
  under BLAKE3 `derive_key("hum/stuff/v1", seed)`, the file named by 24 hex of BLAKE3(`stuff\n{identity}`),
  written crash-safely (src/gui/stuff_store.rs on crates/humanity-core/src/sealed_file.rs).
- Website: IndexedDB `humanity_stuff` (store `parts`, one record per identity keyed by SHA-256 of
  `{identity}\nstuff`), AES-256-GCM under HKDF-SHA-256 of the seed (empty salt, info
  `hum/stuff-web/v1`, non-extractable): web/shared/stuff-store.js. Every save reads the record
  again and merges before it writes (the later change of a thing wins; a thing added or deleted in
  another tab stays added or deleted), so two open tabs lose nothing of each other's; a tab coming
  back into view takes in what the other wrote. The copy-aside and every write wait for the
  browser's commit, not only the request.
- Both apps write the record as the same bytes, held to `scripts/tests/fixtures/stuff-record-v1.json`
  (rung 2's notes carry it between them).
- While a thing is open it stays in the group it was in when it was opened, and is shown whatever
  the filter or search, until Done: typing a new place never moves it out from under the cursor.
- Locked, nothing is read or written and the page says so. A file or record that does not open is
  set aside (renamed, or copied to a key of its own), never written over, and the page says so.
- No server holds any of it, so a server's operator, a subpoena or a breach finds nothing. The
  cost, said plainly on the page: the list is on this device only until rung 2 carries it between
  your own devices, and a lost device without a backup loses it (rung 2 and the family backup slots
  in two-realities.md answer that).

Every algorithm is in docs/reference/cryptography.md ("Your stuff").

## 4. The record

```json
{ "v": 1, "items": [
  { "id": "32 lowercase hex", "name": "Cordless drill", "model": "PCL206B", "count": 1, "place": "Garage, shelf 3",
    "runs_out": false, "lent_to": "Marcus", "notes": "18 V", "created_at": 1765400000,
    "updated_at": 1765400100 } ] }
```

Empty fields are left out; `count` defaults to 1, `runs_out` to false. `model` (2027-01-01) is the number on
the thing's label, which recalls are looked up by, on the device itself (docs/design/real-products.md, rung 2); a list
without it reads as before, so `v` stayed 1. Limits (the same on both
apps): name, place and lent-to 120 characters, model 60, notes 2,000, count 0 to 1,000,000. No backwards
compatibility before v1.0: a later rung changes the shape outright and bumps `v`.

## 5. The rungs

Each rung is a piece of the full feature, never a throwaway.

1. **The list (built 2026-12-10).** Add a thing by name; change its name, how many, where it is kept
   (with the places already used as one-tap picks), lasts or runs out, lent to, notes; delete it
   after a confirmation. Grouped by place, "No place yet" last; a search over every word; filters
   All, Lasts, Runs out, Lent out. One column, so it reads the same on a phone and a television.
   Both apps, each keeping its own list on its own device.
2. **Between your own devices.** Each change goes to your other devices as a sealed note to
   yourself, exactly as Tasks of my own do (`[[hum:stuff:v1]]`, signed, sealed to your own key, in
   your own mailbox); per id the later change wins, a deletion is a tombstone. This is when the two
   apps share one list.
3. **Value, receipts and pictures.** A value per thing in a currency (Wallet's), totals per place
   and overall, the receipt or warranty as a file from Files, a photo; a printable list for
   insurance or after a fire or a theft (the moment this list matters most).
4. **Supplies that run out.** "Tell me below N" on a thing that runs out, a shopping list made from
   what is low, use-by dates on food; a low supply becomes a task in Tasks.
5. **Lending.** When it went out and when it should come back, a reminder; things you borrowed from
   others; lending to a person picked from People, who may accept it with a signature so both sides
   agree it happened.
6. **Shared stuff.** A household's or an organisation's shared list (a family's tools, a village
   tool library for the Philippines pilot), sealed to its members the way organisations are; who has
   the shared ladder now.
7. **Looking after what lasts.** Service dates, a warranty's end, the manual (from the Library or
   Files), "last oiled", and the how-to that teaches the care (How-to).
8. **The game mirror.** The game's inventory and the homestead's storage use the same list ideas,
   so learning one teaches the other; the homestead's supply numbers (two-realities.md) seed what a
   real household needs.

## 6. Budgets

- Per frame: the page draws its list (a few hundred rows at most for most people) with no work
  kept between frames; the list's JSON is made once a frame to see whether it changed. A thousand
  things measured well under a millisecond on the operator's PC is the bar; past that, rung 3 adds
  paging, not a cache.
- Disk: a few hundred bytes a thing. Written only on a change.
- Network: none in rung 1. Rung 2 sends one padded sealed note per change.

## 7. Planned work beside the rungs

- **One sealed-file helper for every private store: done the same day (2026-12-10).** The helper
  moved down to `crates/humanity-core/src/sealed_file.rs` so the network code could use it too, and
  My tasks, Organisations, the Profile's private sections and the synced folders' state dropped their
  own copies of the cipher, the naming and the set-aside rule (KISS, the operator's 2026-11-24 rule).
  Their files' bytes and names did not change; a name test in each store pins its file name, and
  BUG-515 (a second copy set aside in the same second replaced the first) is gone from the two
  stores that had it.
- **The Profile page's Wallet and Market sections** repeat the two pages Stuff's row now opens (the
  no-duplicate-pages rule, 2026-12-10); whether Profile keeps them is the Profile page's own
  question.
