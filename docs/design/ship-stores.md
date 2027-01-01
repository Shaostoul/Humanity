# The ship's stores, and why there is no money in the game

**Status (2026-12-24):** built, on the branch that took the game's money out. Planned: section 6.
**Code:** `crates/humanity-systems/src/stores.rs` (what they keep, taking, giving back); the window
`src/gui/pages/ship_stores.rs`; `src/engine/frame_settles.rs` carries out what is pressed in it;
the fleet ledger `src/relay/handlers/fleet_ledger.rs`. **Data:** `data/ship/stores.ron`,
`data/ship/fleet_ledger.ron`. **The check that holds it:** `tests/no_game_money_lint.rs`.
**Related:** [economy_model.md](economy_model.md) (the principles),
[ship-homes-and-logistics.md](ship-homes-and-logistics.md) (the fleet ledger's design),
[crafting.md](crafting.md), [market-directory.md](market-directory.md) (the Market between real
people), [wallet.md](wallet.md) (the real Solana wallet).

## 1. The decision

The operator, 2026-12-24: "Let's keep anything involving money to the real world only. Trading in HOS
gameplay is merely sharing build codes for whatever the item is." And on the same day: "Resources from
fleet storage are infinite until further notice."

So inside the game nobody has money, nothing has a price, and nothing is bought or sold. Things aboard
are printed, grown, made, shared, given by hand and recycled. Real money keeps its own places, which
are real life: the Market, the Wallet, tips and the books a server's owner keeps.

## 2. Taking and giving back

Every home has a **stores hatch** (a `stores_hatch` machine), and some of the crew hand things out
(`stores: true` in `data/npc/talk.ron`). Both open one window with two lists:

- **Take**: the shelves of `data/ship/stores.ron`, each a kind of thing. Take one, or a material by the
  kilogram. What the backpack has no room for goes home by the freight door; with no home here to send
  it to, nothing is taken. The stores never run out.
- **Give back**: anything the person carries, in any state, a grade at a time, and materials straight
  out of home storage by the tonne. What comes back is used again.

Vehicles are not on the shelves: they are built.

**How it comes home** (built 2027-01-01) is a setting of your own, Settings, Gameplay, **Deliveries** (`deliveries` in
`data/gameplay/levels.json`). **At once**, as shipped: it is there when you press. **By cart**: what you take at home comes to the shelf in your pod with the
next freight cart, within about half an hour, and what you give back at home waits on the shelf until a cart takes it. At the counter in town you always get
it in your hand. What is on its way is kept in your save (`crates/humanity-systems/src/parcels.rs`, `src/engine/parcels.rs`), so nothing is lost when
you leave. The carts are [ship-network.md](ship-network.md), rung 1.

## 3. The fleet ledger

On a server the relay writes down what each person used from the fleet (meals, electricity) and what
they gave it (things handed in at a store in the shared world, spare electricity). Things are counted in
**kilograms** and power in **kilowatt-hours**, each with a balance of its own, in the red or in the
black. A meal weighs what one Basic Ration does. It is for a person to see how they stand; it is
never a debt, never paid, and nobody else can read it (an admin sees the totals once enough people have
one).

## 4. Players

- **Giving by hand** stays: one person holds something out, the other takes it. Who may do that is the
  **Give** choice under Who can reach me (Safety), and the `give` word in a friendship pass.
- **There is no trade window** and there are no sell orders. Both had their own server routes and tables;
  the relay drops the tables (`trades`, `trade_orders`, `trade_history`) when it opens an old database.
- **Sharing build codes** in the game's gallery is a later rung (section 6).

## 5. Rules that must stay true

- No price, no credits and no buying or selling in the game's data, words, save or messages:
  `tests/no_game_money_lint.rs`.
- Everything on a shelf is an item the game knows, once, and has no price field
  (`crates/humanity-systems/src/stores.rs`, its tests).
- Nothing is lost by taking or giving back: what does not fit goes home or stays in the stores.
- A new and an old save start without credits (`crates/humanity-systems/src/persistence.rs`,
  `a_save_holds_no_credits`).
- No recipe makes more than goes in (`tests/recipe_mass_lint.rs`). With no prices this is what keeps
  making things honest.

## 6. What is next

- The gallery: an item shown with its build code, to print it at home.
- Some parts earned in missions rather than taken off a shelf (the operator, 2026-12-24).
- Stores that can run out, when the ship's own making and mining are real enough to fill them. Until
  then they do not.
- Server-held inventories (increment 8 of [ship-homes-and-logistics.md](ship-homes-and-logistics.md)),
  so the ledger need not take a game's word for what was in a backpack.

## 7. What was here before

From v0.747 to v0.1600 the game had credits (10,000 to start, one a day), a trading post that bought and
sold at fixed prices, pay for helping in an attack, trades between players and an order book. Keeping it
honest took three rounds of repricing (BUG-143, BUG-145, BUG-146: loops of buying, crafting and selling
that made money from nothing). All of it left on 2026-12-24. The ship now thanks whoever helped in an
attack instead of paying them. The old design is in git as docs/design/game-economy.md (removed).
