# How many people the steel ship can hold, and its barracks (2026-12-23)

The operator, 2026-12-23: "Let's make every plot assignable. How many homes does that give us? Let's also design a barracks
like location. What's the max amount of people that the drum could house in an emergency? How many could it sustain at peak
indefinite capacity?"

`node capacity.js` works out how many. `node barracks.js` holds the barracks, every wall and bunk in metres, checks it against
the rules, and walks a person and a wheelchair through it. `node plans.js <folder>` draws the plans, `node view.js` the pictures.
The word `below` after any of the last three gives the barracks in a hangar and not on the street.
Every input says where it comes from: S a source, D the project's own plans, J judgement. E numbers are the sources below. An
independent check found faults in the first version; what it changed is at the end.

## The answer, both rings together

| | People | What stops it there |
|---|---|---|
| Homes, one person each | **33,154** | the plots; each barracks, commons or town centre block takes the ground of a few |
| An emergency, everyone in at once | **about 1.7 million, for 9 days** | the homes' toilets at one for 50 (E4), and food |
| The same for a month | **about 550,000** | food |
| Taken in tomorrow and kept | **about 125,000** | the ground, once new beds bear. The stores carry 175,000 for the 120 days until then |
| The ship has lost its air | **66,308 for 8 days**, or 132,616 for 4 | the oxygen in the homes' refuges |
| For good, as the crops stand today | **40,422** | the homes' four greenhouses: 7,268 more than the homes |
| For good, every plot dug as soil beds | **about 125,000** (123,000 to 134,000) | the ground, 370 to 400 m2 of beds a person |
| For good, every plot under water-fed greenhouses | about 215,000 | the ground, at NASA's yields in the ring's own air |
| The ceiling: the underside farmed by lamp too | about 830,000 | the hull can shed no more heat |

**Plan on 125,000 for good.** Gardeners and Biosphere 2 have both had those yields, and the refuges hold as many for the four
days the mining law asks. Higher figures need yields that nobody has had over that much ground.

## The barracks: two numbers

`data/ship/barracks.ron` holds them, for the server and the pages.

| | One barracks |
|---|---|
| Bunks for good | **144**, in four studios of 36 |
| More in an emergency | **676**: 176 on its own floors, 500 in the hangar beside it |
| Barracks the crops can feed today | 50 on the ship, 7,200 bunks |

None stands yet, so the file says `standing: 0` and nobody is offered a bunk that is not there.

## An emergency, the ship working

- **Room is never the limit.** At 45 m2 a person, streets, washing and clinics included (E4 to E6), 1.22 million fit in the
  hangars with the craft moved out, and 0.97 million more on the grass, with no house or garden bed touched.
- **Toilets set the first days.** One for 50 is the emergency phase's figure (E4), one for 20 what follows (E5, E7). From two
  weeks on the homes' own serve 663,000; until day 25 the food would feed more than that, and they need field toilets.
- **Food sets the rest.** Every home keeps a year of dry food. Shared out at the UN's 2,100 kcal a day (E1, E2), with what the
  gardens grow: 1.1 million for 14 days, 550,000 for 30, 300,000 for 60, 215,000 for 90, 175,000 for 120.
- **The air lasts longer than the food.** With 1.66 million aboard and 45% of the grass under camp, carbon dioxide passes
  1,000 ppm on day 4 and is about 1,800 when the food runs out on day 9. NASA's limit of 3,300 would come on day 19.
  Taking it all out would need 33 times the planned scrubbers and 112 MW a ring, 1% of what its reactors make.
- **Oxygen, water and heat are far off.** Nine days use 0.8% of the oxygen. 20 litres a person (E5) is under a third of what
  the condensers return. The crowd's heat is 84 MW a ring beside the lamps' 8,116.

## The air is lost

Each home's refuge has 10 kg of oxygen and canisters for 13.8 kg of carbon dioxide. Oxygen runs out first: 16.8 days for one
person, 8.4 for two, 4.2 for four, 2.8 for six. US law asks 96 hours and 1.4 m2 a person of a mine's refuge (E8). Four to a
refuge have 2.3 m2. **For one ring's loss the other can take everyone in** and feed both crews for 468 days: 34 halls of 500.

## For good

A plot is 1,870 m2, and 80% of it dug leaves 374 m2 for the house, paths and water (judgement). At 2,600 kcal a day:

| How the food is grown | m2 a person | To a plot | People |
|---|---|---|---|
| Soil beds, Ecology Action's book figure (E9) | 403 | 3.7 | 123,073 |
| Biosphere 2, measured for two years (E10) | 369 | 4.1 | 134,297 |
| Soil beds, Ecology Action's staff in 2019 (E9) | 251, paths in | 6.0 | 197,341 |
| Water-fed greenhouses, the ring's air | 229 | 6.5 | 216,738 |
| The same, shut and kept at 1,100 ppm | 158 | 9.5 | 314,113 |

- The book figure, 372 m2, comes without its calories. It is taken as 2,400 a day, which its authors use elsewhere.
- **Other limits:** 10 m2 of open ground a person (master plan 3.13) allows 237,864. The refuges for four days allow 132,616.
- **What has to grow with the people:** the backup scrubbers (19 t a day a ring today, 62 to 68 at 125,000), each home's
  water recycler (one rated for four people) and the seed kept for so many beds.
- **The work is large.** Biosphere 2's crew gave 45% of their working time to food.
- **By lamp:** the hull can shed 3,792 MW a ring more than an ordinary day needs. At 12.3 kW a person that feeds 309,000 more a
  ring, on one full layer of the underside, with nothing spare for a fault. A ceiling, not a plan.

## The barracks

The design is in [home-grid.md section 11.7](../../../design/home-grid.md). It goes below the street, in a hangar with screens for
windows, one under each full-size town centre ([the level around it](../2026-12-23-town-centres/README.md)). A version on the street was
drawn too. Both hold 144. Against the rules read for it:

| | Here | Asked |
|---|---|---|
| Floor a person in a studio | 10.2 m2 | 4.6 m2 (OSHA's labour camps), 6.7 (the US Army's normal least) |
| Between double bunks | 1.55 m | 1.22 m (OSHA), and never three high |
| Toilets, basins, showers for 36 | 4, 5, 5 | 3.6, 3.6, 4.5 (Washington State's building code, dormitories) |
| Refuge | 1.4 m2, 4.2 m3 a person | 1.39 m2, 0.85 to 1.7 m3 (E8) |
| Shelter hall for 500 | 3.7 m2 each with its lanes, 25 toilets, 12 showers, 25 basins | 3.7 m2, 25, 11, 25 (E7) |

`barracks.js` walks a body 0.5 m wide and a wheelchair 0.9 m wide from the street: both reach every bunk, seat, toilet, shower,
lift and garden bed, on both floors, through every doorway. Every studio can be left by either of its two ways alone.

## Not settled, and not checked

- **Waste.** Fifty people to a toilet make about 1,000 litres of water a home a day, and a home's recycler takes 360. Whether
  the ring's own plant covers the rest has no sum yet.
- **Fresh air in a shelter hall:** 500 people need about 4 m3 a second. The hangars' ventilation has no figure in any plan.
- **The front gardens are not counted** as food, and the greenhouses' 3,170 kcal is an upper bound (`home_cell.ron` says so).
- No sum was made for phosphorus, or for the ring's air while the lawns are being dug.
- Heat, drinking water and waste inside a crowded refuge were not worked out.
- One barracks' food, 374,400 kcal a day, is the surplus of 657 homes. Its own beds give 275 g of vegetables a person a day on the street, 124 g below, of
  the 400 g of fruit and vegetables the WHO asks.

## What the first estimates had, and what changed

| The estimate given on the evening of 2026-12-23 | Now | Why |
|---|---|---|
| 1.7 million by floor, 45 m2 (unconfirmed) | the number stands, for toilets and not floor | 45 m2 is confirmed (E4 to E6); there is room for more |
| fed for about 7 days; 400,000 for 30 | 9 days; 550,000 | an emergency's ration is 2,100 kcal, and the gardens go on growing |
| 1 kg of carbon dioxide a person a day; 154 MW a ring | 0.75 kg; 112 MW | breath follows food (E3) |
| 1,000 ppm in 3 days, 5,000 in 3 weeks | day 4, and about 3,600 | the plants take up more as it rises |
| 66,308 in the refuges for over a week | the same, 8.4 days | |
| for good, 82,885 on soil gardens | about 125,000 | that was 2.5 to a plot; the ground gives 3.7 to 4.1 |
| 160,000 to 310,000 with high-yield crops | about 215,000 | 310,000 needs every greenhouse shut and its air enriched |

**The independent check** changed the barracks' place (the first was the plot a new player's home stands on), its inside (a lift
filled its passage, shelves blocked a door and eight bunks), the shelter hall's lanes, and the sums for good: the first version
rounded to whole people a plot and mixed diets of 2,200, 2,400 and 2,600 kcal.

## Sources, read 2026-12-23

- **E1** Emergency Nutrition Network, *Field Exchange* 3, 1 January 1998: "2,100 kcals will now be used for planning purposes".
  ennonline.net/fex/3/summary
- **E2** World Food Programme, 8 January 2025: "the standard 2,100 calories each person needs daily". wfp.org/stories/wfp-food-basket
- **E3** NASA, *Life Support Baseline Values and Assumptions Document*, Rev 2, table 4-1: 1.085 kg of carbon dioxide out, 0.895 kg
  of oxygen in, on 12.778 MJ of food a day.
- **E4** UNHCR Emergency Handbook, emergency.unhcr.org/node/531 (updated 21 October 2026, marked as under revision): "45 sqm per
  person is the recommended standard."; toilets "1 per 50 persons - emergency phase"; showers one for 50.
- **E5** UNHCR Emergency Handbook, 4th edition, camp planning (2016 copy at sswm.info): "45 sqm. per person (incl. kitchen and
  vegetable garden)"; "1 per 20 persons"; "20 litres per person per day".
- **E6** Pym and Hooper, Humanitarian Practice Network, 8 June 2017, on the Sphere Handbook: "minimum usable surface area of 45m²
  for each person". Sphere's own site refuses automated reading, so its text was not read. odihpn.org
- **E7** *Shelter Guidance Aid*, October 2010 (American Red Cross and others): to two weeks 40 square feet a person, a toilet and
  a basin for 20, a shower for 48.
- **E8** 30 CFR 7.505, 7.506, 75.1506 and 75.1507, refuges in coal mines: 15 square feet and 30 to 60 cubic feet a person, 96
  hours, oxygen 18.5 to 23%, carbon dioxide 1.0% or less on average.
- **E9** Ecology Action and **E10** Biosphere 2: the finding
  [2026-10-03-food-land-and-transport-speeds.md](../../findings/2026-10-03-food-land-and-transport-speeds.md), F1 to F4.
- OSHA 29 CFR 1910.142 (temporary labour camps): 50 square feet, beds 36 inches apart, double bunks 48, "Triple-deck bunks are
  prohibited." Washington State WAC 51-50-2902 (dormitories: a toilet for 10, a basin for 10, a shower for 8). WHO, *Healthy
  diet*, 26 January 2026: "at least 400 grams of fruits and vegetables per day". The Army's floor areas:
  [2026-11-13-mothership-sizes](../2026-11-13-mothership-sizes/C-housing-tiers.md).
