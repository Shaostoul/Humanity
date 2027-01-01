# Inside the ship: every kind of place, what stands in it, and what it still lacks

**2027-01-01.** The operator: "We need to finish fully furnishing everything with rooms, logistics, machines, piping, etc." This page says for
every place aboard what it is for, how many there are, what stands in it, what is missing and who does it, and which pieces come first.

**How it was made.** Read from the data and the generator on branch `claude/one-line` (`b070b38c83`), not seen in the game for this page.
Where a line needs a look in the game first, it says so. The numbers are of one ring; the ship has two, and only the first is lived in.
Each place has a design page of its own, linked here; where the two disagree, that page is right about the plan and the data about what stands.

**The last two columns** are the visitor's (2027-01-01): the way from the square of Town 1, where everybody arrives, with its time by the paths `data/maps/ship_find.json`
holds (walking 1.4 m a second; the tram's time has the wait in it), and what somebody who has no home finds there. The operator: "I want people a chance to explore
everywhere. That way we make sure we design everywhere sensibly." They are read from the data; a walk through all of it in the game follows, with marks.

Who: **Ways** is the lane of streets, halls and trams ([ship-network.md](ship-network.md)), **Homes** is Homes and gardens, **Ship** is Ship
design and films, **Light** is Light and sky, **Effects** is Effects and street art.

## 1. In short

- **The halls have a job, and it is half done.** Under every street lies a hall, and every 55 m of it is the berth of the two homes above, where
  a household keeps and builds its car, its mech or its craft. A hall has its street's number: hall 18 is for the homes on Street 18, and home 1's
  berth is in hall 17. Each berth is painted out, 22 by 30 m, with a charging post and rings to tie a craft to. Nothing stands on any of the 16,005.
- **The town is furnished but not plumbed.** Its rooms have tables, beds, counters and shelves. In no public building is there one toilet, washbasin,
  water pipe or air duct, and the only cables are the cameras'.
- **Rooms you look into from the street are bare.** Neighbours' homes and the commons in the neighbourhoods are drawn without any furniture or machines.
- **About 430 plots a ring are bare ground:** the public stairs, the ramps and the air shafts are counted by the generator, but have no design.
- **Goods reach homes, not the town.** The carts serve the shelves of the homes. The cargo hall has a lift for crates, but its shaft ends at the ceiling:
  nothing comes out above, in the shops, the food hall or the mess halls.
- **The plants that keep everybody alive stand nowhere:** water, air and the 33 reactors are counted, and nobody can see them.

## 2. On the ground, under the glass

| Place | For | How many | Stands today | Missing | Who | From the square of Town 1 | There for a visitor |
|---|---|---|---|---|---|---|---|
| **Your home** | One person's life, and food for nearly all of it | 16,005 plots of 34 x 55 m; 3,003 open; five plans (`data/homes/shipped/`) | House, four glass houses, garden, coop, about 60 machines (`data/machines/home_cell.ron`), lamps, lift | Signs of use; the pipes and cables between its machines need a look in the game | Homes | 2.5 min on foot; the pod 20 s more by its lift | A visitor has no home: the example home stands in for it (Your home, Show your home) |
| **The neighbours' homes** | The same | 12 stand whole near you, the rest are seen from outside | Rooms, lamps, doors, gardens | All furniture and machines (`neighbours.rs` draws them without) | Homes | 1 to 5 min on foot, on every street | The outside, and a knock at the door |
| **Parks** | Rest, play, a shared orchard | About 430; four stand near Main Street | Orchard, lawn, allotments, low walls, three lamps | Benches, a pond, things to play on, a tap for the beds, a place for tools | Homes | 1.4 min on foot (3 Street 19), 2.3 (4 Street 17) | An orchard, a lawn, beds |
| **Neighbourhood commons** | Meals, laundry, parcels, first aid, tools within five minutes of every home | About 215; two stand near Main Street | Building, lamps, green with fruit trees and beds | Every table, stove, washer, locker and cable | Homes | 3.5 min on foot (4 Street 22) | Empty rooms to walk through |
| **Public stair** | The way down for everybody, over each tram stop | About 215, 160 of them over stops | Nothing: no design. Only the three stops of the running tram have a stair and lifts | The stair house: stair, two lifts, lamps, sign | Ways, Homes | Under the glass on the square itself: a stair, two lifts | A ride down with a view of the hall |
| **Ramp** | Carts, cars and animals, up and down | About 108 | Nothing | A round ramp 33 m across, its gate, its signs | Ways | No way: a bare plot | Nothing |
| **Air shaft** | The ring's air in and out, with a small park over it | About 108 | Nothing | Grilles, fans, the park | Ways, Homes | No way: a bare plot | Nothing |
| **Streets**, 37 | To your door | 37 round the ring, 6 m wide, 14.6 km each | Paving, lamp posts, trees, flowers at the gardens' edge, patterns that glow at night | Somewhere to sit, water, bins, a stand for bicycles, signs of use | Ways, Effects | At the square's edge | Colored lines that lead somewhere, tiny trains, paintings that glow at night |
| **Avenues** | Between blocks, and the trams' and lanes' lines under them | 64: eight of 11.5 m at the towns, 56 of 7.5 m | The same | The same, and a notice board at each corner | Ways, Effects | At the square's edge | The same |
| **Pasture** | 440 sheep, 60 goats, 40 cows | One belt, 68 m wide, right round | Grass, fence | The animals, troughs, a barn ([ship-animals.md](ship-animals.md), its rungs 3 and 4) | Homes | 6.5 min by tram and on foot, past the Hub Green | Nothing: no animals yet |
| **Three rows kept free** | A race track, a sea, a stream | One row each, right round | Meadow | All three ([master plan 1.30](mothership-master-plan.md)) | Ship | The stream's row begins at the square; the other two are 6.5 min by tram, past the Fore Green | Nothing |
| **Greens at the tram's ends** | The stop's square | Two (`fore-green`, `hub-green`) | Lawn, trees, seven lamps, the stop's glass head | Benches, shelter, something to go there for | Homes | 6 min by lift and tram | Trees, a lawn, the nearest view of the glass front |
| **The glass roof** | Daylight, and the air held in | One over each ring, from 30 m up | Panes, beams, clouds under it | A way up, and something to look out from | Ship, Light | **Seen from everywhere, no way up** | Nothing |
| **The ring's two ends** | The glass front, and the wall toward the other ring | 1,190 m before home 1 and 1,480 m behind it | The glass and the wall, as they are seen from the greens | Nobody has said what stops a walker there: no wall of the ring is in the walk's own list of walls (`wall_collision.rs` gets the places' walls alone) | Ship, Ways | 7 to 8 min by tram and on foot, past each green | The widest view there is, and no place made for it |

## 3. The towns

Eight a ring. The first stands on Main Street; the seven others are copies of it that lie beyond the homes that are open.

| Place | For | Stands today | Missing | Who | From the square of Town 1 | There for a visitor |
|---|---|---|---|---|---|---|
| **The square** | Meeting, arriving, choosing a home on the floor map | Fountain, café tables, two stalls, benches, screen, mirror, cameras, book box | Nothing first. Signs of use | Homes, Effects | You arrive here | The floor map, the fountain, a mirror to choose your looks at, a screen, a book box |
| **Town hall** | Council, offices, reading, quiet | Six rooms: desks in the offices, 67 chairs in the council chamber, 21 bookcases in the reading room, lamps | Its washrooms and its store are empty rooms. No pipe and no duct | Homes | Half a minute on foot; its roof by stair or lift | Books to read, a planted roof to walk on |
| **General Services** | The public respawner, first aid, a bed for who has none | Respawner, four beds in the medbay, ten bunks | Lockers, washing, a desk with somebody at it; the barracks for 144 are planned under the square ([home-grid.md 11.7](home-grid.md)) | Homes | Half a minute on foot | Beds, the respawner |
| **The mall** | Food, things to take home, nothing costs money | Food hall for 120, café, six shops, market with 140 shelves and 14 freezers | Goods: nothing in the data puts any on a shelf (look in the game first). A kitchen's water, drain and hood. A washroom. How goods come in | Homes, Ways | 1 min on foot | Six shops, a café, a food hall, a market |
| **The two Commons** | Mess halls for the homes near the town | Kitchen, tables, recreation, first aid, mending, market, glasshouse | The same: water, drains, washrooms, goods coming in | Homes, Ways | 4 min on foot each | Meals, looms, mushrooms, a glasshouse, a place to play |
| **The seven other towns** | The same as the first | Pictures of themselves, seen from across the ring: the town stands as itself only where homes are open, and the next is 1.8 km round | Everything a body can stand in | Ways, Homes | 22 min on foot round the ring, along any street | Nothing yet |
| **Visitors' hangar and lock** | Guests arrive | Nothing: designed ([home-grid.md 11.8](home-grid.md)) | All of it | Ways, Ship | No way: not built | Nothing |

## 4. Under the floor

| Place | For | How many | Stands today | Missing | Who | From the square of Town 1 | There for a visitor |
|---|---|---|---|---|---|---|---|
| **Your pod** | Making and mending, water, power, and the refuge | One under every home | Yours: workbench, refinery, printers, recycler, battery, tank, refuge with its own air. Everybody else's is a closed shell | Signs of use | Homes | Only down a lift of a home one may go into; the roller door from outside is shut | Machines, the refuge |
| **Yards** | Loading, between the pods | 36 strips of 19 m, round the ring | Floor, lamps, pipes, ducts, painted ground, doors, your shelf | What people leave there: pallets, a trolley, a bin | Ways | 0.4 min by lift, then a door | Lifts' feet, a cart that comes by |
| **Halls** | Berths for the homes' cars, mechs and craft, and the road to them | 37, each 55 m wide and 14.6 km round | Road, cart track, rails, drain, girders, five rows of lamps, air ducts, four pipes, cable tray, painted berths, charging posts, fire hoses, signs | Everything a berth holds; people; a way out for craft (locks in the hull) | Ways, Ship | 0.4 min by lift, then a door | A cart to ride on, 1.7 m numbers on the walls |
| **Cargo hall** | The ship's stores for a town | One | 928 crates, 145 pallets, crane, lifter, belts, packing machine, dock, a lift shaft to the ceiling, a place to watch from | The upper end of that lift; one for each of the other towns | Ways | 3 min by lift and on foot | A crane and a lifter at work, a place to watch from |
| **Lanes** | Carts and cars along the ship | 48 | Paving, doors, posts, signs | Traffic besides the cart | Ways | 1 min by lift and on foot | The cart |
| **Trams** | Along the ship, and round the ring | 16 lines and one round | One line, one car, three stops, each with a hall, a platform and a foot | The other 15, the round one, a second track ([rung 2](ship-network.md)) | Ways | 0.3 min by stair or lift | A ride of 5 min with a view into the halls |
| **Water and air plant** | What everybody drinks and breathes | About 69,000 and 17,000 m² a ring ([master plan](mothership-master-plan.md)) | Nothing | Tanks, filters, fans, pumps, and the pipes that already run through the halls ending in them | Ways, Homes | No way: not built | Nothing |
| **Reactors and switchgear** | 33 of 302 MW a ring (`data/ship_power.ron`) | 33 | Nothing: counted | A place, a shape, the cables from them | Ship, Ways | No way: not built | Nothing |
| **Gene vaults** | Seeds and cells of 100,000 kinds ([gene-vault.md](gene-vault.md)) | Two planned | Nothing: counted | All of it | Homes | No way: not built | Nothing |
| **Fire walls, steel doors, shutters** | A hole or a fire stays small ([ship-life-support.md 13](ship-life-support.md)) | At both walls of each hall, and across it every 228 m | The walls and their doors | The steel doors, the shutters | Ways | On every way below | Doors that open as you come |

## 5. Between and behind the rings

| Place | For | Stands today | Missing | Who | From the square of Town 1 | There for a visitor |
|---|---|---|---|---|---|---|
| **The second ring** | 16,005 homes more | Its homes are drawn; nobody lives there | Everything above, from the same rows | Ways, Homes | **Seen, no way in** | Nothing |
| **Three still rings** | Hold what turns; the way from ring to ring | Their shape | The track, the cars, the rooms ([rung 3](ship-network.md)) | Ship, Ways | **Seen, no way in** | Nothing |
| **The disc** | Docks, yard, tanks, engines, repair bay | Its outside: eight piers, 16 cranes, 16 tanks, eight banks of engines, the bay with its door | Any inside: nobody can go in | Ship | **Seen from outside alone**, as a ghost in a world of your own (F9) or on the Maps page; no way in | Nothing |
| **The hull outside, its armor and its petals** | Shield, daylight, power | The bare steel, the armor's leaves, the petals, floodlights, small lit windows along the repair crews' walk | The walk itself, a lock to go out by, a suit | Ship, Light | **Seen from outside alone**, as a ghost in a world of your own (F9) or on the Maps page; no way out | The look of it |
| **The bow and its mast** | The lookout, and the ship's eyes | The mast, 785 m, with a glass observatory 50 m across at its tip | A way there, and any inside | Ship | **Seen, no way in** | Nothing |
| **The middle** | Being planned anew by Ship | | | Ship | **Seen, no way in** | Nothing |

## 6. The first five

What people see first and most often comes first: the way from home to town, the town, then the halls the tram looks into. Each piece is one data file, its
drawing and one test, and its rows fill every place of its kind at once. Each says its cost per frame before the next one starts.

1. **Things along the street.** Benches, a tap, bins, a stand for bicycles, a notice board at the corners, set out by rule like the street lamps
   (`data/ship/street_lamps.ron`). *Fills:* 37 streets and 64 avenues. *You see it* on the 180 m from your door to the square. *Who:* Ways
   the rule, Homes the models, Effects the wear.
2. **Behind the windows.** The same machine lists that furnish your home furnish the neighbours' homes near you, and the neighbourhood commons get a list
   of their own: tables, kitchen, washers, parcel lockers. Only what can be seen from outside is drawn, and only near you. *Fills:* every home and about 215
   commons. *Who:* Homes.
3. **The town's water, drains and air.** One washroom as a set (toilets, basins, hand dryer, pipes in the wall, a vent), and for each public kitchen its
   sink, drain, hood and cable. *Fills:* the town hall, the mall and both Commons, in all eight towns. *Who:* Homes.
4. **A berth in use.** What stands on a home's 22 by 30 m, as six or so sets dealt by lot like the homes' plans: a car on its stand, a craft under a cover, a mech being
   built at a bench, a rack of parts, a boat, or only the rings in the floor. Nearest whole, far away as plain shapes. *Fills:* 16,005 berths.
   *You see it* out of every window of the tram. *Who:* Ways, with one small craft from Ship.
5. **Goods up into the town.** A goods lift from the hall below to the mall's service yard, pallets that come and go by the clock like the cart's
   crates, and the goods on the shelves. *Fills:* eight towns. *To settle first:* where the lift comes up. The cargo hall's shaft stands 125 m round the
   ring from the town's edge, the mall's yard lies over the next hall, and the plan of the barracks wants that yard for its stair. *Who:* Ways the lift and
   the pallets, Homes the shelves.

**After them:** the stair house, the ramp and the air shaft (three designs, 430 bare plots); the water and air plant, in a hall the tram passes
([home-grid.md 10.2](home-grid.md) proposes the ground under the air shafts and the towns); signs of use everywhere; the herds; then rung 2 of the network, which makes one line into all of them.

**What holds them up:** the halls cost more per frame than their plan allows today ([ship-network.md, section 5](ship-network.md)). Pieces 1 to 3
do not touch the halls. Piece 4 does, and waits until the lamps' shadows down there are cheaper.
