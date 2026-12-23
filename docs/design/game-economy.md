# The game's economy: credits, the trading post and its prices

**Status (2026-12-11):** built. Credits, the trading post and passive income since v0.747; the
equipment registry since v0.750, its armour since v0.761; every trade good an item since v0.1453.0
(BUG-143); no recipe resells for profit since v0.1455.0 (BUG-145); a better craft grade capped by its
parts price since v0.1463.0 (BUG-146, 2026-10-05). Dormant: the age-based starting balance (the
formula is in the code since v0.91.0, 2026-04-10, and nothing calls it) and `data/economy.ron` (no
code reads it). Planned: section 7.
**Code:** `crates/humanity-systems/src/economy/mod.rs` and `economy/parts.rs`; the engine's bridge in
`src/engine/frame_settles.rs`; the window in `src/gui/pages/vendor.rs`; `Wallet` in
`crates/humanity-core/src/ecs/components.rs`. **Data:** `data/trade_goods.ron`, `data/equipment.csv`,
the `quality_levels` of `data/manufacturing.ron`, `data/items.csv`, `data/recipes.csv`,
`data/containers/fluids.ron`; `data/economy.ron` and `schemas/economy.toml` (neither read).
**Related:** [economy_model.md](economy_model.md) (the principles an economy here is held to),
[crafting.md](crafting.md), [loadouts.md](loadouts.md) (section 2, worn gear),
[market-directory.md](market-directory.md) (the Market between real people),
[ship-homes-and-logistics.md](ship-homes-and-logistics.md) (the fleet ledger),
[wallet.md](wallet.md) (the real Solana wallet, which has nothing to do with game credits),
[world-save-format.md](world-save-format.md).

## 1. What it is for

The game has one money, **credits** (CR), whole numbers only. A player earns them by selling things
at the **trading post** (a vendor that buys and sells at fixed prices), by a small daily
**passive income** and by helping when the ship is attacked (2.7), and spends them at the same post. The economy's job in the game today is to
give gathering and crafting somewhere to go (sell the surplus), to make a missing tool or seed
buyable, and to price goods so that no loop of buying, crafting and selling makes money from nothing.

Credits are a game number in the save file. They are not the real-life money on the Wallet page (a
Solana wallet, [wallet.md](wallet.md)) and not the "credits" an order on the Market page names (an
order there records a sale and moves nothing: section 6).

## 2. How it works

### 2.1 The wallet

`Wallet { credits: i64 }` (`components.rs:1113`) sits on the player entity. A new character starts
with `Wallet::default()`, 10,000 CR (`components.rs:1117`; a fresh save writes the same,
`src/engine/save_slot.rs:235`). The balance is saved in the world save's `credits` field, where -1
means "no wallet saved" and leaves the running balance alone on load
([world-save-format.md](world-save-format.md)). A server's save is its own file, so a player's
credits on a server are separate from their offline home's.

Credits change in exactly five places: `vendor_buy` (`economy/mod.rs:330`), `vendor_sell`
(`:399`), `vendor_sell_from_home` (`:370`, a material sold straight out of home storage), the passive
income in `EconomySystem::tick` (`:503`), and `pay` in `attack_jobs.rs` (`:437`): what the ship pays
somebody who helped in an attack (section 2.7). Quests, dialogue and the fleet ledger pay no credits.
(Checked against the code 2026-12-23.)

### 2.2 Passive income

`EconomySystem` (`economy/mod.rs:361`, registered at `src/engine/sim_boot.rs:440`) adds game time
(`time::scaled_dt`, so it follows the time speed) to a timer and, each time the timer passes one game
day (`GameTime::seconds_per_day`, from the hours-per-day setting), pays 1 CR into every `Wallet`. The
rate is a number written into `EconomySystem::new()`, not read from data. The timer is not saved, so
a part day is lost at each restart, and no income is paid for time away.

### 2.3 Trading-post prices

`data/trade_goods.ron` gives each good a `base_value` in credits (258 goods on 2026-12-11, every one
an `items.csv` item, which `every_shipped_trade_good_is_an_item` enforces). From it:

- **The post charges** `ceil(base x 1.25)`, at least 1 (`vendor_sell_price`, `:101`).
- **The post pays** `floor(base x 0.5)` for an ungraded or standard good (`vendor_buy_price`, `:107`).
- **For a graded good** (a hand-made tool, garment or piece of furniture: [crafting.md](crafting.md)
  section 2.4) it pays by `vendor_buy_price_graded` (`:117`), below.

The file's own scale is "1 CR ~ 1 minute of unskilled labor" (`trade_goods.ron:55`).

### 2.4 The grade price and its parts cap

Each grade has a `price_multiplier` in `data/manufacturing.ron`: poor 0.4, standard 1.0, good 1.5,
excellent 2.5, masterwork 5.0, and defective 0 with `sellable: false` (the post refuses it with "scrap
or recycle them"). Paid on the whole price, a masterwork made from parts bought at the post sold back
for more than the parts cost, as often as anyone liked (BUG-146). So `parts::graded_pay`
(`economy/parts.rs:260`) pays, for a grade whose multiple `m` is above 1:

```text
  the smaller of   m x standard
                   parts - (parts - standard) / m
```

where `standard` is what the post pays for a standard one and `parts` is the good's **parts price**:
the least it costs to make one from goods bought at the post, or made from goods bought there. The
rules around it (`parts.rs:1-40`):

- A good whose parts cost no more than a standard one fetches gets no grade bonus at all.
- A good no recipe makes from the post's goods has no parts price, and its grade is paid in full.
- Below standard the multiple applies as it is (poor pays 0.4 of standard).
- So buying the parts, crafting and selling back never makes money at any grade, and each better
  grade still fetches more than the one below it wherever the parts cost more than a standard one.

The parts prices are worked out once per load (`TradeGoodsRegistry::with_parts_prices`, `:70`) by
`parts::parts_prices` (`:213`): a walk over `data/recipes.csv` (`cheapest_costs`, `:152`) that starts
every stocked good at the post's price and lowers each item to the cheapest recipe that makes it,
crediting a recipe's other outputs at the post's standard price, for up to 100 rounds
(`MAX_ROUNDS`); a walk still falling after that means a cycle of recipes makes goods from nothing, and
is logged. **Tap water counts as free** (the `tap` items of `data/containers/fluids.ron`), because a
craft draws it from the home's tanks, which no one pays credits for (`parts.rs:71-89`).

The trading post window computes the same `graded_pay` from the catalog's numbers, so the price it
lists for a grade is the price a sale pays (`vendor.rs:4-6`).

### 2.5 Buying and selling

The window is opened from the trading post machine's walk-up card (a `trading_post` machine in
`data/machines/home.ron`, whose card grows a Trade button, `src/engine/frame_cards.rs:545`,
`hud.rs:2118`) or from a character whose talk card grants trade (`trades: true` in
`data/npc/talk.ron`, the maintenance robot; `Action::OpenTrade`, `src/gui/talk/card.rs:166`). The
window records an intent (`pending_vendor_buy` or `pending_vendor_sell`); the next frame
`frame_settles` (`src/engine/frame_settles.rs:267-377`) settles it against the player's `Inventory`
and `Wallet`:

- **Buy** (`vendor_buy`): refuses an unknown good and a short balance, then adds the items by volume
  and, if any would not fit, takes back what did and refuses before charging. Paid goods are never
  lost.
- **Sell** (`vendor_sell`): one grade at a time (`ItemStack::quality`); refuses a defective grade and
  a count the player does not hold; removes that grade's items and pays.
- A trade that goes through is practice for the trading skill (`vendor_trade` in
  `data/skills/practice.json`, 8 XP).

The catalog the window lists is built **once per run**, on the first frame the registry exists, from
the goods that are also items, sorted by category then name, each with its buy, sell and parts price
(`frame_settles.rs:279-310`). The HUD and the window show the balance from `wallet_credits`, copied
from the player's `Wallet` every frame.

### 2.6 The equipment registry

`data/equipment.csv` (244 rows) says what an item does when worn or held: its slot, insulation in clo,
five armour values (kinetic, thermal, energy, chemical, radiation), a weapon's damage, damage type and
range, `stat_modifiers` in the status-effect grammar (`stat:value:op`, `op` multiply or add), how it is
held (`grip`, a row of `data/characters/grips.ron`) and the combat skill a strike trains. It lives in
the economy module because both it and the trade goods are per-item tables joined on `items.csv` ids
(`economy/mod.rs:135-137`). `EquipmentRegistry` (`:183`) folds the worn items for its readers:
`clo_total` for the body-heat model (`food.rs:1332`), `armor_from_worn` for combat resistance, capped
at 0.85 per damage type so nothing makes a wearer immune (`frame_settles.rs:506`),
`net_stat_multiplier` for walking speed (`frame_move_setup.rs:55`) and `stat_add_total` for carrying
capacity in kilograms (`inventory/mod.rs:1374`). How gear is worn, and what it should become, is
[loadouts.md](loadouts.md).

### 2.7 Pay for helping in an attack

When something gets into a shared part of the ship ([alien-invasions.md](alien-invasions.md) section
10), the ship pays whoever helped. The amounts are `data/attacks/jobs.ron`'s:

| What | Pays |
|---|---|
| Anything done about an attack, a brace set, an attacker stopped or somebody treated while it was on: once, when it is over (`helped_pays`) | 25 CR |
| Mending the door they broke, on the last step (`pays`) | 15 CR |
| Treating one of the crew who was hurt, on the last step (`pays`) | 5 CR a person, three people at most |

A drill pays nothing. Attacks come only in a player's own world, never on a server.

## 3. Data and modding

**`data/trade_goods.ron`**: a RON list of `(id, name, category, base_value, weight_kg, description)`.
Only `id` and `base_value` set prices; the post lists `name` and groups by `category`. To sell
something new, add its `items.csv` row first, then a trade good with the same id. Rules the checks
hold (section 5): every id is an item; no recipe's output sells back for more than its inputs cost at
the post (the file's header lists the repricings that took, `trade_goods.ron:28-40`); a vehicle sells
for no less than its parts.

**`data/manufacturing.ron` `quality_levels`**: the grade multiples and whether a grade is sold
([crafting.md](crafting.md) section 2.4).

**`data/equipment.csv`**: one row per wearable or holdable item; the header comment in the file cites
the sources of each clo value.

**When an edit takes effect:** the registries load at startup and once more the first time the 3D
world opens in a run (`src/engine/registries.rs:128` for equipment, `:201-224` for trade goods);
leaving and re-entering re-reads nothing, so after the world has opened an edit needs a restart. The
window's catalog is built once per run (section 6). Check edits with `just validate-data` and `just test-lib economy`.

**`data/economy.ron`** describes a fuller design: the currency, an age-based starting balance (1 CR
per day alive, from age 13, birth date immutable), passive income that accrues offline for up to 365
days, earning rates, fixed payouts, inflation control, taxation, trade fees and anti-exploit rules.
**No code reads it.** It is built into the exe (`embedded_data.rs:288`) and can be exported like any
other data file, but editing it changes nothing in the game. Its header and `trade_goods.ron`'s both
say "Loaded by AssetManager, hot-reloadable", which is not true of either.

**`schemas/economy.toml`** describes a `PlayerWallet` component and a `TransactionLog`, neither of
which exists; the component is `Wallet` and no transaction history is kept.

## 4. Interfaces

- **DataStore:** `trade_goods_registry` (`TradeGoodsRegistry`, with its `parts` map),
  `equipment_registry`, `quality_levels`, `item_registry`, `game_time`.
- **ECS:** `Wallet` on the player; `Inventory` for the goods; `Controllable` marks the player.
- **GuiState:** `vendor_open`, `vendor_goods` (`GuiTradeGood`: id, name, category, buy, sell and parts
  price), `pending_vendor_buy`, `pending_vendor_sell`, `vendor_status` (the receipt or refusal),
  `wallet_credits`, `machine_card_vendor`.
- **Functions other code calls:** `vendor_buy`, `vendor_sell`, `parts::graded_pay` (the window),
  `parts::cheapest_costs` and `parts::parts_prices` (the economy checks and the loader).
- **Save:** `WorldSave::credits` ([world-save-format.md](world-save-format.md)).
- **Dev tooling:** the dev IPC's player state reports `credits` (`src/engine/ipc.rs:5460`).

## 5. Rules that must stay true

- **No loop of buying, crafting and selling makes money**, at any grade:
  `no_recipe_resells_for_more_than_its_inputs_cost` (BUG-145) and
  `parts::tests::no_grade_sells_back_for_more_than_its_parts_cost` (BUG-146) walk the shipped data.
  A masterwork still fetches more than a standard good: `a_masterwork_still_fetches_more_than_a_standard_good`.
- **Every trade good is an item** (`every_shipped_trade_good_is_an_item`, BUG-143), so the post never
  lists something the game cannot hold.
- **Vehicles are priced and built from what they weigh:** a vehicle recipe's inputs weigh 1.0 to 1.25
  times the vehicle (`vehicle_recipes_weigh_what_the_vehicle_weighs`; the raft is exempt), and no
  vehicle sells for less than its parts (`no_vehicle_sells_for_less_than_its_parts`).
- **Paid goods are never lost**, and a sale is priced by its grade: `vendor_buy_and_sell_round_trip`,
  `a_sale_is_priced_by_grade`.
- **Tap water is free in the parts walk**, as crafts get it:
  `the_games_parts_prices_count_tap_water_as_a_craft_gets_it`; the loaded post caps a grade by its
  parts (`src/engine/registries.rs`, `the_loaded_trading_post_caps_a_grade_by_its_parts`).
- **No outfit makes its wearer immune:** `armor_from_worn_sums_and_caps`.
- **Passive income is paid per game day:** `passive_income_pays_the_wallet_each_game_day`.

## 6. Limits and known gaps

- **The age-based starting balance is not applied.** `EconomySystem::calculate_starting_credits`
  (`economy/mod.rs:387`) computes 1 CR per day alive from a `YYYY-MM-DD` birth date with approximate
  calendar arithmetic, and only its tests call it. The `Wallet` comment says it applies "once identity
  profiles carry a birth date"; no plan in PRIORITIES or the ROADMAP schedules that (searched
  2026-12-11). Everyone starts with 10,000 CR.
- **`data/economy.ron` is unread** (section 3), and the passive-income rate is code.
- **The catalog is built once per run** (`src/engine/frame_settles.rs:282`, the first frame both
  registries are there). The registry is read again when the world first opens, so a `trade_goods.ron`
  edit made between starting the game and first opening the world reaches what a sale settles at but
  not the window's list, until a restart. (Corrected 2026-12-11: re-entering the world re-reads nothing.)
- **Receipts and refusals are English** built in shared code (`vendor_buy`, `vendor_sell`), not word
  keys.
- **One trading post, fixed prices.** No stock, no demand curve and no other vendors with their own
  prices. `parts.rs` explains why a demand curve was not the fix for BUG-146 and that one could sit on
  top of the parts cap later (`parts.rs:40-56`).
- **Trades between players move items, never credits.** A Market trade is guarded by both people
  confirming, not held in escrow: the relay keeps no inventories (`src/relay/storage/trading.rs`,
  `src/gui/pages/market_trades.rs`). An order-book "fill" only records the sale; no items and no
  money move. The fleet ledger values what a player used from the ship and gave it in CR
  (`data/ship/fleet_ledger.ron`), as a balance shown to them, never taken from their wallet.
- **A graded item loses its grade when equipped** and taken off again (BUG-475, open), which also
  loses what it would have sold for.

## 7. What is next

Written plans:

- **The vehicle pipeline**: the right station per vehicle class and real bills of materials for the
  `assemble_*` kit recipes (PRIORITIES, "Economy and crafting follow-ups", 2026-10-04; ROADMAP's
  vehicle pipeline, building).
- **Items the data names that are not items yet** (`herbal_tea_0`, `brass_key_0`) and weight mismatches
  between trade goods and items (the same PRIORITIES entry).
- **Server-held inventories** (ship homes increment 8), which a real escrow for trades between players
  needs ([ship-homes-and-logistics.md](ship-homes-and-logistics.md), and the fleet ledger's header).
- **A population economy** is listed as future work in the ROADMAP.

Suggestions (mine, not planned anywhere): either read `economy.ron` (at least the passive income and
the starting balance) or reduce it to what the game does and mark the rest as design; rebuild the
vendor catalog whenever the registry reloads; correct the two "Loaded by AssetManager" headers and
`schemas/economy.toml`.

## 8. Where to look

- `crates/humanity-systems/src/economy/mod.rs`: `TradeGood` (`:25`), `TradeGoodsRegistry` (`:40`),
  prices (`:101-130`), `EquipmentDef` (`:143`), `EquipmentRegistry` (`:183`), `vendor_buy` (`:295`),
  `vendor_sell` (`:326`), `EconomySystem` (`:361`), and the tests at the bottom.
- `crates/humanity-systems/src/economy/parts.rs`: the grade rule and why (module notes), the parts walk.
- `src/engine/registries.rs`: loading, with the parts prices attached.
- `src/engine/frame_settles.rs:267-377`: the wallet mirror, the catalog, settling a trade.
- `src/gui/pages/vendor.rs`: the trading post window. `src/gui/pages/hud.rs:222`: the balance on the HUD.
- `data/trade_goods.ron` (its header explains the price rules and the history of the repricing),
  `data/manufacturing.ron`, `data/equipment.csv`.
