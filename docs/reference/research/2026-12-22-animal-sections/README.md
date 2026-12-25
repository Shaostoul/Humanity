# Which farm animals can share ground, and which cannot

Read and worked out 2026-12-22, for the plan that divides a ring's floor into sections for animals.
The question (operator, 2026-12-22): "What livestock animals can share a living area and which can't?"

**How to read it.** Each figure is marked **sourced**, **derived** (the sum is in `sums.js` beside this
file, `node sums.js`) or **judgement** (mine, with no authority behind it). Names in [square brackets]
point to the Sources list at the end. This is research for a game and a teaching tool. It is not
veterinary advice, and a real keeper should ask a vet.

**What was assumed.** The ring as designed today: 38 km2 of floor, 1 g, about 20 C (68 F) all year with
no frost, sealed air, 17,055 homes of one person on 34 x 55 m (112 x 180 ft) plots, 436 parks of one
plot each, grass growing 20 t of dry matter a hectare a year with 40% of it eaten
(`docs/design/ship-life-support.md` 12.4).

## The short answer

1. **Never together, and never one after the other: chickens and turkeys.** Chickens carry blackhead
   without looking ill, it kills most turkeys, and the ground stays infected for years. Every home has
   hens, so turkeys need ground no hen has used, or should be left out.
2. **Pigs live alone.** They swap flu with birds and people, and their feed and slurry can poison sheep.
3. **Ducks and geese get their own pen and house**, apart from chickens and turkeys.
4. **Rabbits get their own enclosure**, apart from poultry above all.
5. **Sheep, goats, cattle, and horses or donkeys are the animals that can share grass**, each with a
   condition. For worms, sheep and goats count as **one** animal. Cattle and horses are the useful
   partners, because they mostly do not share the sheep's worms.
6. **Sharing grass is not sharing a building.** House each kind apart (judgement; the reasons are in the
   table).
7. **Ground must rest about 90 days between visits by sheep or goats, never less than 65.** The 35-day
   rule often quoted is for hot countries. The ship is not hot enough for it.

## 1. Every pair

Three separate questions, because the answers differ:

- **Building:** housed in the same pen or the same air.
- **Together:** on the same pasture at the same time.
- **In turn:** one kind follows the other onto the same ground.

**Yes**, **If** (with the condition given) or **No**. "J" in the last column means the verdict, or that
part of it, is judgement.

### Sheep

| With | Building | Together | In turn | Why, and the condition | Basis |
|---|---|---|---|---|---|
| Goats | If | If | No gain | They share worms, so they count as one flock and one rest clock. Give each its own mineral: goat mineral has copper that poisons sheep. Give enough feeding space, or goats push sheep off the feed. The Merck lungworm page advises against grazing them together | [Worms-MO], [Copper], [Goat-needs], [BC-graze], [Lungworm] |
| Cattle | No | If | **Yes** | A good pair: most worms are not shared. Keep lambs of 6 to 10 months away from cattle (they shed the most catarrhal fever virus), never keep sheep near bison or water buffalo or deer, keep cows away at lambing, no cattle mineral where sheep reach it | [MCF], [Worms-MO], [UMN-graze]; building J |
| Pigs | No | No | If | Pig feed and slurry carry copper. Both get erysipelas. Pigs can, rarely, catch the sheep's catarrhal fever. Wild pigs kill newborn lambs. In turn only with no pig slurry on the sheep's grass, and a full rest | [Copper-NI], [Erysipelas], [MCF], [Pigs-lambs]; in turn J |
| Chickens | No | If | **Yes**, hens second | Hens may follow the flock. Keep hens' feed shut away from sheep (copper, and grain overload), and never put poultry litter where sheep graze or lie: it has killed whole groups by botulism | [Copper], [Grain], [Botulism], [SARE] |
| Ducks | No | If | If | As for chickens, and keep ducks off the sheep's drinking water | [Botulism]; J |
| Turkeys | No | If | If | Erysipelas strikes both and lasts in soil for weeks or longer. Only where neither has had it. Feed and litter as for chickens | [Erysipelas], [Botulism] |
| Horses, donkeys | No | If | **Yes** | A good worm break both ways. Watch a donkey with lambs: some hurt or kill them, so keep it apart at lambing. No medicated sheep feed near horses | [Worms-PA], [Horse-worms], [Donkey-guard], [Ionophores] |
| Rabbits | No | No | If | Rabbits need their own safe run. A moved run may follow. Johne's disease has been found in wild rabbits | [Johnes]; J |
| Fish | n/a | n/a | n/a | Fence the bank. No manure spread within 10 m (33 ft) of the water, no trampled bank within 5 m (16 ft) | [Water-rules] |
| Bees | n/a | If | Yes | Fence round the hives, and 3 m (10 ft) of clear flight path in front | [Bees-TX]; J |

### Goats

| With | Building | Together | In turn | Why, and the condition | Basis |
|---|---|---|---|---|---|
| Cattle | No | If | **Yes** | As sheep with cattle. Goats' own virus of this family is known in deer; whether it harms other kinds "is not known". Test both for Johne's disease, which passes between them; no raw milk from one fed to the other's young | [MCF], [Johnes], [Johnes-ON], [Worms-MO] |
| Pigs | No | No | If | As sheep with pigs. Goats stand copper better, though not without limit. In turn after a full rest | [Copper], [Goat-needs]; J |
| Chickens | No | If | **Yes**, hens second | Hens' feed shut away (grain overload, and medicated feed), no poultry litter | [Grain], [Botulism]; J |
| Ducks | No | If | If | As for chickens, with separate water | [Botulism]; J |
| Turkeys | No | If | If | Feed and litter as for chickens | [Botulism]; J |
| Horses, donkeys | No | If | **Yes** | Worms mostly not shared. Goat feed may hold monensin, which kills horses | [Ionophores], [Worms-PA] |
| Rabbits | No | No | If | Own run, as with sheep | J |
| Fish | n/a | n/a | n/a | Fence and strip as with sheep | [Water-rules] |
| Bees | n/a | If | Yes | As with sheep. Goats climb and push at fences, so fence the hives well | [Goat-code], [Bees-TX]; J |

### Cattle

| With | Building | Together | In turn | Why, and the condition | Basis |
|---|---|---|---|---|---|
| Pigs | No | No | If | The pig virus of Aujeszky's disease kills cattle in days, so only with pigs tested free of it. Separate feeds. In turn after a rest | [Aujeszky]; J |
| Chickens | No | If | **Yes**, hens 2 to 3 days behind | Common practice: hens scratch dung pats apart. How well that controls flies is disputed (section 3). No poultry litter on cattle grass | [SARE], [Broiler-trial], [Botulism] |
| Ducks | No | If | If | No litter, separate water, and note that bird flu has crossed between dairy cattle and poultry farms | [H5N1-cattle], [Botulism]; J |
| Turkeys | No | If | If | As ducks | [H5N1-cattle], [Botulism]; J |
| Horses, donkeys | No | If | **Yes** | Good worm partners. Cattle feed with monensin must be out of reach: a dose cattle live through kills horses | [Horse-cattle], [Horse-worms], [Ionophores]; building J |
| Rabbits | No | No | If | Trampling; Johne's as above | [Johnes]; J |
| Fish | n/a | n/a | n/a | Fence and strip. Piped water for cattle, not the pond | [Water-rules], [Johnes] |
| Bees | n/a | If | Yes | Fence the hives | [Bees-TX]; J |

### Pigs

| With | Building | Together | In turn | Why, and the condition | Basis |
|---|---|---|---|---|---|
| Chickens | No | No | If | Pigs can catch bird flu and human flu together and mix them. Bird tuberculosis lasts years in soil and infects pigs. In turn only between groups tested clean | [Flu-pigs], [BC-graze], [Bird-TB]; in turn J |
| Ducks | No | No | No | The same, and ducks carry flu without looking ill | [Flu-pigs], [Bird-flu-UK]; in turn J |
| Turkeys | No | No | No | The clearest case: pig flu is recorded crossing to turkeys, and erysipelas strikes both | [Flu-turkeys], [Flu-both-ways], [Erysipelas] |
| Horses, donkeys | No | No | If | Pig feed may hold an ionophore. Rooted ground is unsafe footing. After reseeding | [Ionophores]; J |
| Rabbits | No | No | If | Pigs eat small animals | J |
| Fish | n/a | n/a | n/a | An old Asian system feeds ponds with pig manure. Not where people swim or drink, and not with ducks on the same pond (flu) | [Fish-farming]; J |
| Bees | n/a | If | Yes | A strong fence, or pigs push the hives over | J |

### Chickens

| With | Building | Together | In turn | Why, and the condition | Basis |
|---|---|---|---|---|---|
| Ducks | No | No | If | "Keep ducks and geese in a separate pen or building away from other birds." In turn after a rest | [Bird-flu-UK], [Birds-MD]; in turn J |
| Turkeys | No | No | **No, for years** | Blackhead. Chickens carry it, turkeys die of it, worm eggs keep it in the soil, boots and earthworms move it | [Blackhead], [Turkeys-PA] |
| Horses, donkeys | No | If | Yes, hens second | Keep poultry feed locked up: it may hold monensin | [Ionophores]; J |
| Rabbits | No | No | If | Hens foul rabbits' food and water and can carry salmonella. In turn after a rest | [Rabbits-birds]; in turn J |
| Fish | n/a | n/a | n/a | Hen houses over ponds are an old system. Not over water people swim in or drink | [Fish-farming]; J |
| Bees | n/a | Yes | Yes | Hives raised, 3 m (10 ft) flight path kept clear | [Bees-TX]; J |

### Ducks, turkeys, horses and donkeys, rabbits, fish

| Pair | Building | Together | In turn | Why, and the condition | Basis |
|---|---|---|---|---|---|
| Ducks + turkeys | No | No | If | Ducks can carry bird flu without signs. In turn after a rest, and only if no chickens used the ground | [Bird-flu-UK], [Birds-MD]; in turn J |
| Ducks + horses, donkeys | No | If | Yes | Feed locked up, separate water | [Ionophores]; J |
| Ducks + rabbits | No | No | If | As chickens with rabbits, and wetter | [Rabbits-birds]; J |
| Ducks + fish | n/a | **If** | n/a | Ducks on a fish pond is an old, working system. Keep pigs off that pond, people out of it, and leave a bank ducks cannot dig away | [Fish-farming]; J |
| Ducks + bees | n/a | Yes | Yes | As chickens | J |
| Turkeys + horses, donkeys | No | If | Yes | Turkey feed may hold monensin | [Ionophores]; J |
| Turkeys + rabbits | No | No | If | As chickens | [Rabbits-birds]; J |
| Turkeys + fish | n/a | n/a | n/a | Fence and strip | [Water-rules]; J |
| Turkeys + bees | n/a | Yes | Yes | As chickens | J |
| Horses, donkeys + rabbits | No | No | If | Trampling | J |
| Horses, donkeys + fish | n/a | n/a | n/a | Fence and strip | [Water-rules]; J |
| Horses, donkeys + bees | n/a | If | Yes | Fence. Never a horse tied or stabled beside hives, where it cannot run | [Bees-TX]; J |
| Rabbits + fish | n/a | n/a | n/a | Nothing shared | J |
| Rabbits + bees | n/a | Yes | Yes | Hives out of the run | J |
| Fish + bees | n/a | Yes | n/a | Bees need water near them; a shallow edge serves | J |

**Horses with donkeys**, inside the one row: donkeys carry lungworm without much sign and give it to
horses, so test and treat donkeys first [Lungworm].

## 2. The leads, checked

| Lead | Finding |
|---|---|
| Sheep and goats share worms | **Right.** "While sheep and goats share many of the same parasites, cattle and horses do not." [Worms-PA] |
| Goat minerals carry copper that poisons sheep | **Right, but too narrow.** Any feed or mineral not made for sheep can do it, and so can pig slurry on their grass. Goats need 15 to 25 mg of copper per kg of dry feed, sheep 5 to 8 [Goat-needs]. "copper is a cumulative poison" [Copper-NI]. One three-year trial spread copper-rich slurry with no deaths [Slurry-trial, summary only], so the danger rises with the dose |
| Sheep give cattle a virus that can kill them | **Right, but overstated as a ban.** Ordinary cattle (European breeds) "are a relatively resistant species"; the disease comes "sporadically", and when it does it "is typically fatal". Bison are over 1,000 times more easily infected [MCF]. A Norwegian study found signs of infection in 25% of cattle on farms with past outbreaks, and it did not depend on how close the sheep were [MCF-Norway, summary only]. Grazing them together is normal, with the conditions in the table |
| Chickens give turkeys blackhead | **Right, and stronger than put.** "Chickens are typically subclinical carriers, but mortality rate in turkeys is commonly 80%–100%." "There are no approved treatments or vaccines." It covers ground used earlier too: "turkeys should not be put on ground contaminated by chickens" [Blackhead] |
| Pigs, poultry and flu | **Right.** Strongest for turkeys and ducks. People matter as well: "it is not uncommon for human seasonal influenza viruses to become established in pigs" [Flu-pigs] |
| Pigs may eat lambs | **Right for wild pigs, not shown for farm pigs.** "Pigs kill and eat lambs shortly after birth." [Pigs-lambs] is about feral pigs. I found no authority on farm pigs. Treat it as a reason for caution at lambing, not as a fact about every pig |
| Poultry feed additives poison horses | **Right, but too narrow.** The same drugs are approved in cattle, goat, sheep, rabbit and pig feeds too. Half of horses die at 2 to 3 mg of monensin per kg of body weight, against 20 to 80 for cattle [Ionophores]: about 1 to 1.5 g for a 500 kg (1,100 lb) horse (derived). The danger is the feed, not the bird. **A ship that mixes no such drug into any feed does not have this problem** |

**Not on the list of leads, and worth adding:** poultry litter kills sheep and cattle by botulism. "In
total 230 lambs died" from two loads of litter in a field, and "It is illegal to use poultry litter as
bedding material for other livestock." in the UK [Botulism]. On the ship, hen litter goes to compost and
crops, never to a park that is grazed.

## 3. Resting the ground

### How long

Worm larvae hatch from dung, climb the grass and wait to be eaten. Rest works by letting them starve.

| What | Figure | Mark |
|---|---|---|
| Egg to a larva that can infect | "as little as six days" [Worms-PA]; 8.7 days on average at 20 C | sourced; derived |
| So the longest visit to one paddock | about 4 days, so nothing hatches and is eaten in the same visit | sourced [Worms-MO], and follows from the row above |
| Rest, hot tropics | 35 days | sourced [Worms-MO] |
| Rest, temperate places | "more than 65 days" [Worms-MO]; "65 days or more" [Worms-PA]; "3–6 months (depending on the climate)" [Worms-Merck] | sourced |
| Larvae left on the grass at 20 C after 35, 65, 90 and 180 days | 41%, 19%, 10%, 1% | derived from a published worm model [Worm-model] |
| **Rest to plan for on the ring** | **90 days; never under 65** | judgement, from the rows above |

**Why not 35 days.** Larvae live on stored food, and heat burns it faster. In Tonga they lasted 3 to 7
weeks [Tonga, summary only]. The model says a larva lives 1.67 times as long at 20 C as at 27 C (81 F),
which makes that 5 to 12 weeks here (derived). Missouri puts larvae at their toughest in "warm (65-85
degrees Fahrenheit), moist conditions" [Worms-MO], and the ring is 68 F for ever. There is no frost, no
drought and no summer to clear the ground.

**What stays uncertain.** I found no field measurement at a steady 20 C, only the model. The model also
has larvae sheltering in soil, where they live far longer: counted together, a tenth are still alive
after about 270 days. Ninety days cuts worms down. It does not clear them. Real flocks should be checked
by counting eggs in dung.

**Other rules that cost nothing:** leave 10 cm (4 in) of grass, since larvae stay low [Worms-PA],
[BC-graze]; cut a crop of hay between visits [Worms-MO]; keep dung beetles, which cut larvae "by 30% or
more" [Worms-MO].

### Other ground that needs longer

| After | Before | Rest | Mark |
|---|---|---|---|
| Chickens | Turkeys | Never; worm eggs last "many months or years" [Blackhead] | sourced |
| Pigs | Pigs | At least 6 months between groups [Pigs-outdoors]. Roundworm eggs last 6 to 9 years in the ground, and rest does not remove them [Pig-worms] | sourced |
| Pigs or sheep | Turkeys | Avoid; erysipelas lives in soil "for up to 5 weeks, and likely much longer" [Erysipelas] | sourced fact, judgement rule |
| Birds with tuberculosis | Birds or pigs | Never; "may persist in soil for many years" [Bird-TB] | sourced |
| Animals with Johne's | Any grazing animal | Over a year [Johnes] | sourced |
| Footrot in sheep or goats | Sheep or goats | Over 7 days: the germ lasts "a maximum of 7 days" off the foot [Footrot] | sourced |
| Any grazing animal | **Children playing, picnics** | **3 weeks**, droppings picked up at the start, grass cut short [Ecoli-fields] | sourced |

### Who usefully follows whom

1. **Sheep and goats, then cattle or horses.** Each eats the other's worm larvae, which then die. Best
   with cattle of two years or older; calves can keep the sheep's worm going [Worms-MO]. A few kinds of
   worm are shared, so it helps and does not cure.
2. **Horses, then cattle, sheep or goats.** Young horses grazed with cattle passed 50% fewer worm eggs
   [Horse-cattle].
3. **Cattle or sheep, then hens two or three days behind.** Widely done, and it spreads dung [SARE]. One
   controlled trial with meat chickens found it "may not be an effective method for controlling larvae
   of dung pat breeding flies" [Broiler-trial, summary only]. Teach it as good for soil and hens, and
   say the fly claim is unproven.
4. **Pigs last**, just before ground is dug and reseeded [BC-graze].

### Does it fit the parks?

**Yes for the rest period, but the grass is less than assumed.** A 4-day visit and 90 days' rest means
each flock needs about 24 parks. The earlier sum took the whole 78 ha of parks as grass. The park as now
drawn (`data/homes/shipped/park.ron`) has fruit trees round three sides and vegetable beds along the
street, so (all derived):

| Ground open to the flock | Grass on the ring | Sheep, if **every** park is grazed | Flock that fits one park |
|---|---|---|---|
| Whole park | 81.5 ha | 1,117 | 60 |
| All but the vegetable beds | 59.3 ha | 812 | 44 |
| Only the open lawn, trees fenced off | 37.7 ha | 516 | 28 |

With half the parks grazed, those become about 560, 405 and 260. So **500 sheep needs either every park's
lawn or grazing under the trees.** Goats eat "up to 50% of their diet by nibbling shrubs and trees, if
available" [Goat-code], so they do not belong in the orchard parks (judgement). Whether sheep bark the trees
was not researched.

A grazed park is shut to play for 4 days and then 21 more: 27% of the time on a 94-day round. On a
39-day round it would be shut 64% of the time, a second reason for the long rest.

## 4. Keeping sections apart

### Distances real authorities use

| What | Distance | Source |
|---|---|---|
| New livestock buildings and slurry stores from homes, England: closer than this needs full planning permission | 400 m (1,300 ft) | [Planning-400] |
| Large pig and poultry farms: a plan for smell and noise if anyone lives within | 400 m | [Farm-permit] |
| Manure spread near a spring, well or borehole | none within 50 m (160 ft) | [Water-rules] |
| Manure spread near rivers and lakes | none within 10 m (33 ft) | [Water-rules] |
| Trampled ground near fresh water | none within 5 m (16 ft) | [Water-rules] |
| Sheep to cattle, catarrhal fever virus | shown at 70 m (230 ft); to bison 5.1 km (3.2 miles) | [MCF] |
| Beehives from a property line | 25 ft (7.6 m), with a 10 ft (3 m) flight path | [Bees-TX] |

The 400 m figures are triggers for a closer look, not proof of harm at 399 m. They are about buildings
and slurry, not about a few hens in a garden.

### Goats and lungs

**This is the finding I would weigh most.** In the Dutch Q fever outbreak, "Persons living within 2
kilometres of an affected dairy goat farm (>400 animals) had a much higher risk for Q-fever than those
living more than 5 kilometres away (Relative risk 31.1" [Q-fever]. Separately, the Dutch health institute
reports: "The risk of pneumonia is higher if people live within 2000 metres of a goat farm." It adds that
"It is difficult to prove that the bacteria found in the goat stables were the direct cause" [Goat-farms].

A ring is 2,670 m from edge to edge, so one goat farm in the middle has **about a quarter of the ring, some
4,400 people, within 2 km** (derived). These studies are about large housed dairy herds, one of them sick.
They do not show that a small grazing flock harms its neighbours. They do argue against one big goat
barn in the ring's shared air.

### What it means for the homes next door

At 445 people a square kilometre, a building in mid-ring has about 224 people within 400 m (derived).
**No place among the homes meets the 400 m rule.** So:

- **Parks take grazing animals, never barns, slurry or manure heaps** (judgement, from the rule).
- **Barns go in the farm band or under the floor, with their own air**, cleaned before it joins the
  ring's. RSPCA holds ammonia in hen houses under 20 ppm [Hens], and Canada's goat code calls for
  action over 25 ppm [Goat-code]. Those limits are for animals in a barn. A home needs far less, and I
  did not research the figure.
- **The home's three hens stay.** The home's coop and run are far below any of these thresholds
  (judgement).

### Quarantine

| Kind | Period | Source |
|---|---|---|
| Sheep, cattle, advice to farmers | "A minimum of twenty-one to twenty-eight days" ; "at least 30 days" | [Quarantine-SRUC], [Quarantine-NADIS] |
| Goats | "at least 30 days", with dung checked for worm eggs before worming and 10 to 14 days after | [Goats-AL] |
| Cattle, sheep, goats entering the USA | "not less than 30 days" | [US-import] |
| Pigs entering the USA | "not less than 15 days" | [US-import] |
| Poultry entering the USA | 30 days; hatching eggs until hatched, then 30 days more | [US-import] |
| Horses entering the USA | 7 days or more; 60 from African horse sickness regions | [US-import] |
| New birds for a small flock | "3 to 4 weeks of isolation" | [Birds-PA] |
| After any animal arrives on a UK farm, nothing leaves | 6 days for cattle, sheep and goats; 20 for pigs | [Standstill] |

**For the ship (judgement): 30 days for everything, 60 for cattle**, since UK cattle from places with much
tuberculosis are tested 60 days after they arrive [Quarantine-SRUC2]. Quarantine catches what shows or can be tested in that
time. It does not catch quiet carriers.

### One belt round the ring

The plan (`docs/design/ship-animals.md`) uses one row pair of the grid as pasture, all the way round.
`belt.js` beside this file has its sums: 92.8 ha of grass, 440 sheep, 60 goats and 40 cows with their young,
a lap of 94.5 days with 90 days' rest, 900 L of milk a day, for 478 homes. (The first sums said 474 homes and 92 ha, from the ring's average share of shared
places. Counted plot by plot on the ship generator's grid, 2026-12-23: 478 homes, 12 parks and 6 commons give way, and a
stair, 4 ramps and 3 shafts stay. Three flocks and 4.5 days a stop rest the ground 90 days only on 63 blocks, a radius of
2,266 m or more.)

## 5. Good lives

Minimums from named standards. A home that people are proud of gives more.

| Kind | Indoors, each | Outdoors, each | Company | What it needs to do | Source |
|---|---|---|---|---|---|
| Sheep | Ewe 1.2 to 1.4 m2; with lambs 2.0 to 2.2 (UK code). RSPCA asks more: 1.8 to 2.1, and 3.0 to 3.3 with lambs | about 730 m2 of the parks' grass (derived) | A flock (judgement on number) | Graze; lie dry, never on full slats | [Sheep-code], [Sheep-RSPCA] |
| Goats | Doe 1.5 m2, buck 2.8; 17% more if horned | about 960 m2 of the same grass for a doe in milk (derived), and browse | "Goats are herd animals and must have both physical contact with other goats and enough space" | Climb, hide, browse shrubs; shelter from wet | [Goat-code] |
| Cattle | 10 m2 at 700 to 799 kg: 7 bedded, 3 loafing | about 0.87 ha for a dairy cow (derived) | "Cattle have a strong instinct to herd, so they should not be isolated." | Pasture through the growing season, which here is all year (derived) | [Beef] |
| Pigs | Sow 2.25 m2 in a group; a finished pig over 110 kg 1.0 m2 | 15 to 25 sows a hectare: 400 to 670 m2 a sow (derived) | A group | Root, wallow, shade; no nose rings where it can be avoided | [Pig-code], [Pigs-outdoors] |
| Chickens | No more than 9 hens a m2 | 4 m2 at any time, 5 over the flock's life (derived). The plan's 10 m2 is double | A flock | Scratch, dust-bathe, perch; one nest to 5 hens | [Hens] |
| Ducks | No more than 17 kg a m2 | 2 m2 (EU label rule) | A flock | **Open water to get their whole body into, by 21 days old** | [Ducks], [EU-range] |
| Turkeys | No more than 25 kg a m2 | 4 m2; 6 for the EU "traditional" label | A flock | Range 8 hours a day | [Turkeys], [EU-range] |
| Horses | Loose box 3.65 x 3.65 m (12 x 12 ft) | 0.5 to 1.0 ha (1.25 to 2.5 acres): 3 to 5 parks | "the company of other horses is by far the better option" | Graze and move most of the day | [Horses] |
| Donkeys | 9 m2 for a pair | 0.2 to 0.4 ha (0.5 to 1 acre) | A bonded friend: donkeys can fall ill, even die, if suddenly parted | Dry ground, plain fibre; rich grass harms them | [Horses] |
| Rabbits | One area of 3 x 2 m, 1 m high, for two | The same space, always open to them | "Rabbits suffer if kept alone" | Run, stand upright, hide, eat hay | [Rabbits-space] |
| Fish | Trout: 60 kg a m3 in tanks, 15 in enclosures | A pond | Shoal, for most farmed kinds (judgement) | Oxygen and clean water | [Trout] |
| Bees | A hive | Flowers within about 2 miles (3 km) | The colony | Fly, find water | [Bees-TX] |

**Which fish suit 20 C?** Tilapia, a warm-water fish, grows best at 25 to 32 C, so 20 C is cool for it
[Tilapia]. Common carp grows best at 23 to 30 C but spawns from 17 to 18 C and lives through cold winters
[Carp]. Trout likes cooler water (judgement). Heating a pond is easy; the standard for it is missing: the
tilapia review itself notes a "notable lack of detailed, species-specific welfare guidelines".

## 6. What the ship changes

**The ship starts clean, and can stay cleaner than any farm.** No wild ducks bring bird flu, no ticks, no
foxes, no soil that ever held a farm. What boards is what will be aboard.

| Can be kept out, if done at boarding | How | Mark |
|---|---|---|
| Liver fluke | No host snail, no fluke: eggs hatch in water and need a mud snail [Fluke] | derived |
| Aujeszky's disease | Test. US commercial pig herds have been free since 2004 [Aujeszky] | sourced |
| Blackhead | Bring poultry as hatching eggs, hatched aboard in clean incubators, never as grown birds. The worm that carries it lives in the gut and the soil | derived |
| Pig roundworm | Clean piglets on ground that never held pigs. Once in the soil it is there for years [Pig-worms] | derived |
| Goat arthritis virus (CAE) | Test, and raise kids on heat-treated colostrum. Test sheep as well: the two kinds pass it to each other [CAE], [CAE-WSU] | sourced |
| Catarrhal fever virus | Lambs weaned early and kept apart: "Sheep can be produced that are free of virus by early weaning and isolation." [MCF] | sourced |
| Footrot | It lives 7 days at most off the foot [Footrot], so the animal is what brings it: check every foot during quarantine | sourced; the check is judgement |
| Toxoplasma (lamb and kid loss, danger in pregnancy) | Cats are the only animals that spread its eggs [Cats]. Test cats, keep them off feed and bedding | derived |
| Neospora (the commonest cause of lost calves) | Dogs spread it [Dogs]. No raw meat or afterbirth for dogs, no dog dung on pasture | derived |

| Will probably come aboard whatever is done | Why |
|---|---|
| Sheep and goat stomach worms | "Sheep and goats naturally harbor some internal parasites, and eradication is not feasible." [Worms-MO] |
| Johne's disease | Quiet carriers bring it in, and tests miss early cases [Johnes], [Johnes-ON]. Buy only from herds tested every year |
| E. coli O157 | "Animals show no symptoms and there is no way of knowing when they are infected" [Ecoli-fields]. Always wash hands; always rest a park before play |
| Mycoplasma in poultry | Carried by healthy hens, and passed inside the egg [Turkeys-PA], so eggs must come from tested breeders |
| Erysipelas | Healthy carriers [Erysipelas] |
| Flu | People bring it |
| Varroa mites | Bought bees come with them [Varroa] |

**The other side of being clean.** Animals that never meet worms "do not develop protective immunity, and
they suffer severe clinical signs, even as adults, on first exposure" [Worms-Merck]. One wormy ram boarding
late could hurt a worm-free ring badly. Clean is worth having only if every later arrival is held to the
same rule.

**Keep a section's troubles in it (judgement).** Boots, tools, carts and dung carry most of these. One kind,
one set of boots and tools, one route for dung.

## 7. What I looked for and did not find

- **How to test for and vaccinate against Q fever, and how worm-free or disease-free founder flocks are
  raised.** Both searches were refused by the search tool's safety filter, and I did not try another way.
  These two matter to the plan, and need a vet or a person to look them up.
- A measured life for worm larvae at a steady 20 C. The worm model's own paper could not be read; its
  formulas come from a later paper by some of the same group that prints them.
- Any authority on farm pigs, rather than wild ones, eating lambs.
- Any source on horses hurting sheep or cattle, or on sheep barking fruit trees.
- A way to raise bees free of varroa at boarding.
- A welfare standard for carp or tilapia, or a named one for bees.
- An ammonia limit fit for homes rather than barns.
- Veterinary authority for rabbits with poultry beyond the Rabbit Welfare Association.
- Pages that refused automated reading or failed, not tried again: The Donkey Sanctuary, USDA APHIS (its
  guidance was read on Penn State's copy), PubMed Central, the RSPCA pig and full sheep standards, ATTRA's
  multispecies grazing guide, Mississippi State's bee page.

## Sources

All read 2026-12-22. "Summary only" means the full paper was not readable and only its abstract was read.
Dates are the page's own; "no date" means none was found on it.

**Disease and poison**

- **[MCF]** Malignant Catarrhal Fever in Animals. Merck Veterinary Manual (A. S. Lear), reviewed Feb 2022,
  updated Sept 2024. https://www.merckvetmanual.com/generalized-conditions/malignant-catarrhal-fever/malignant-catarrhal-fever-in-animals
  "Transmission from sheep to cattle has been demonstrated at distances of at least 70 m in cattle and up to
  5.1 km in bison." "bison being >1,000 times more susceptible to infection than cattle are" On the goat
  virus: "Whether this strain of virus causes disease in species other than deer is not known."
- **[MCF-Norway]** Study of 43 farms, Journal of Veterinary Diagnostic Investigation, 2009, doi
  10.1177/104063870902100216. **Summary only**, through Europe PMC. "The prevalence of infection in cattle and
  swine seemed not to be influenced either by their age or the degree of contact with the sheep and goats."
- **[Blackhead]** Histomoniasis in Poultry. Merck (R. Beckstead), Mar 2024.
  https://www.merckvetmanual.com/poultry/histomoniasis/histomoniasis-in-poultry
  "Because H gallinarum ova can survive in soil for many months or years, turkeys should not be put on ground
  contaminated by chickens." "any contact between turkeys and other galliformes should be avoided"
- **[Turkeys-PA]** Backyard Turkey Health. Penn State Extension, updated June 15, 2026.
  https://extension.psu.edu/backyard-turkey-health "Raising chickens and turkeys on the same site poses
  increased disease risk to the turkeys."
- **[Birds-PA]** Biosecurity: Protecting Your Birds from Disease. Penn State Extension, updated May 13, 2016.
  https://extension.psu.edu/biosecurity-protecting-your-birds-from-disease "Never mix different species in the
  same flock."
- **[Birds-MD]** Diseases (small flocks). University of Maryland Extension, updated June 5, 2023.
  https://extension.umd.edu/resource/diseases "NEVER run a mixed species flock."
- **[Bird-flu-UK]** Bird flu (avian influenza): how to prevent it and stop it spreading. UK Government, updated
  13 November 2026. https://www.gov.uk/guidance/bird-flu-avian-influenza-how-to-prevent-it-and-stop-it-spreading
  "Ducks and geese do not always show signs of bird flu. This means they can quickly pass it on to other birds."
- **[Flu-pigs]** Influenza in Pigs. Merck (S. A. Dee), July 2026.
  https://www.merckvetmanual.com/respiratory-system/respiratory-diseases-of-pigs/influenza-a-virus-in-swine
  "they are able to replicate influenza viruses of avian and human origin"
- **[Flu-turkeys]** H3N2 Influenza Virus Transmission from Swine to Turkeys, United States. CDC, Emerging
  Infectious Diseases 10(12), Dec 2004. https://wwwnc.cdc.gov/eid/article/10/12/04-0581_article "We report the
  interspecies transmission of this virus to turkeys in two geographically distant farms in the United States in
  2003"
- **[Flu-both-ways]** Virology Journal 4:129, 2007.
  https://link.springer.com/article/10.1186/1743-422X-4-129 One strain passed both ways between pigs and turkeys.
- **[H5N1-cattle]** USDA APHIS guidance on bird flu in livestock, as hosted by Penn State's agricultural law
  centre, file dated 5 May 2026.
  https://aglaw.psu.edu/wp-content/uploads/2026/05/1-Guidance-APHIS-HPAI-Livestock-5.5.26.pdf Describes spread
  from dairy to poultry premises.
- **[Bird-TB]** Tuberculosis in Poultry. Merck (S. Sanchez), Mar 2024.
  https://www.merckvetmanual.com/poultry/tuberculosis/tuberculosis-in-poultry "M avium may persist in soil for
  many years; therefore, contaminated premises should not be used to raise poultry, swine, or other susceptible
  species."
- **[Erysipelas]** Erysipelothrix rhusiopathiae infection in animals, overview. Merck (T. L. Forde), July 2025.
  https://www.merckvetmanual.com/generalized-conditions/erysipelothrix-rhusiopathiae-infection/erysipelothrix-rhusiopathiae-infection-in-animals
  "an opportunistic bacterial pathogen that affects primarily swine, turkeys, and sheep" "Subclinical carriers are
  the usual source"
- **[Ionophores]** Ionophores Use in Animals. Merck (M. A. Mercer), Sept 2022, updated Sept 2025.
  https://www.merckvetmanual.com/pharmacology/antibacterial-agents/ionophores-use-in-animals "the median lethal
  dose for monensin in horses is 2–3 mg/kg, 20 mg/kg in dogs, and 20–80 mg/kg in cattle." "There are no specific
  treatments or antidotes" Also University of Arizona Extension az2090, Sept 2024,
  https://extension.arizona.edu/publication/identifying-and-mitigating-ionophore-poisoning
- **[Copper]** Copper Toxicosis in Animals. Merck (S. Fritz), Apr 2026.
  https://www.merckvetmanual.com/toxicology/copper-poisoning/copper-poisoning-in-animals "other livestock feeds
  often contain enough copper to be problematic."
- **[Copper-NI]** AFBI warns about risk of chronic copper poisoning in sheep. Agri-Food and Biosciences
  Institute, Northern Ireland, no date found.
  https://www.afbini.gov.uk/news/afbi-warns-about-risk-chronic-copper-poisoning-sheep-0 "grazing pastures which
  have been dressed in pig slurry are typical scenarios"
- **[Slurry-trial]** Copper-rich pig slurry on grassland and grazing sheep, Journal of Agricultural Science
  (Cambridge). **Summary only.**
  https://www.cambridge.org/core/journals/journal-of-agricultural-science/article/effect-of-disposing-high-rates-of-copperrich-pig-slurry-on-grassland-on-the-health-of-grazing-sheep/0C6BE8DBE72FC01AD672E4ADA9AAC695
  Against it, ewes died on pasture spread with pig slurry: JAVMA 198(1), 1991, **summary only**,
  https://www.osti.gov/biblio/5889071
- **[Goat-needs]** Nutritional Requirements of Goats. Merck (R. J. Van Saun), July 2025.
  https://www.merckvetmanual.com/management-and-nutrition/nutrition-goats/nutritional-requirements-of-goats "The
  dietary copper requirement for goats is 15–25 mg/kg dry matter, which is much greater than that for sheep (5–8
  mg/kg dry matter)."
- **[Grain]** Grain Overload in Ruminants. Merck (P. D. Constable), June 2022.
  https://www.merckvetmanual.com/digestive-system/diseases-of-the-ruminant-forestomach/grain-overload-in-ruminants
- **[Botulism]** Botulism in farmed ruminants. UK Government (APHA), 1 November 2018.
  https://www.gov.uk/government/publications/botulism-in-farmed-ruminants/botulism-in-farmed-ruminants "150 of 500
  ewes died. This was through direct contact with broiler litter."
- **[Pigs-lambs]** Livestock predation. Queensland Department of Primary Industries, 2025.
  https://www.publications.qld.gov.au/dataset/59296df6-9f20-40a7-a5c2-d19f502f14c5/resource/f23b63ba-d3f9-4b00-856f-57c9c82bda30/download/livestock-predation.pdf
- **[Aujeszky]** Pseudorabies in Pigs. Merck (T. Molitor), Mar 2026.
  https://www.merckvetmanual.com/nervous-system/pseudorabies/pseudorabies-in-pigs
- **[Johnes]** Paratuberculosis in Ruminants. Merck (W. Grünberg), Sept 2026.
  https://www.merckvetmanual.com/digestive-system/intestinal-diseases-in-ruminants/paratuberculosis-in-ruminants
  "Herds or flocks become MAP-infected by introduction of subclinically infected carriers"
- **[Johnes-ON]** Johne's disease in sheep and goats. Ontario, updated September 28, 2026.
  https://www.ontario.ca/page/johnes-disease-sheep-and-goats
- **[Fluke]** Fasciola hepatica in Ruminants. Merck (L. R. Ballweber), Nov 2021.
  https://www.merckvetmanual.com/digestive-system/fluke-infections-in-ruminants/fasciola-hepatica-in-ruminants
  "Eggs hatch only in water"
- **[Lungworm]** Lungworm Infection in Animals. Merck (L. R. Ballweber), Oct 2021, updated Nov 2026.
  https://www.merckvetmanual.com/respiratory-system/lungworm-infection/lungworm-infection-in-animals "donkeys are
  the prime source of pasture contamination for horses"
- **[CAE]** Caprine Arthritis and Encephalitis. Merck (E. John), Mar 2026.
  https://www.merckvetmanual.com/generalized-conditions/caprine-arthritis-and-encephalitis/caprine-arthritis-and-encephalitis
- **[CAE-WSU]** Small Ruminant Lentiviruses and CAE testing. Washington State University, 10 Nov 2022.
  https://waddl.vetmed.wsu.edu/2022/11/10/small-ruminant-lentiviruses-srlv/ "Yes, sheep and goats can transmit
  SRLV to each other."
- **[Footrot]** About footrot in sheep. Agriculture Victoria, updated 07 Jan 2021.
  https://agriculture.vic.gov.au/biosecurity/animal-diseases/sheep-diseases/footrot-in-sheep/about-footrot-in-sheep
  "The bacteria can only survive away from the foot for a maximum of 7 days, even in ideal conditions."
- **[Cats]** Toxoplasmosis in Animals. Merck (G. A. Moré), May 2026.
  https://www.merckvetmanual.com/infectious-diseases/toxoplasmosis/toxoplasmosis-in-animals "Felids are the only
  definitive hosts"
- **[Dogs]** Neosporosis in Animals. Merck (J. Carnevale), Mar 2025.
  https://merckvetmanual.com/infectious-diseases/neosporosis/neosporosis-in-animals "the most common cause of
  abortion in cattle"
- **[Varroa]** Varroa mites. University of Minnesota Bee Lab, current December 18, 2026.
  https://beelab.umn.edu/varroa-mites "purchased bees come with mites"

**Worms, rest and grazing in turn**

- **[Worms-MO]** Publication G2613. University of Missouri Extension, Apr 2025.
  https://extension.missouri.edu/publications/g2613 "The survival period of larvae can range from 30-35 days in
  tropical regions to more than 10 weeks in temperate areas." "In temperate regions, 5 days of grazing followed by
  a rest period of more than 65 days is recommended."
- **[Worms-PA]** Prevent Parasites Through Grazing Management. Penn State Extension, updated April 9, 2026.
  https://extension.psu.edu/prevent-parasites-through-grazing-management
- **[Worms-Merck]** Overview of Gastrointestinal Parasites of Ruminants. Merck (G. VanHoy), June 2023.
  https://www.merckvetmanual.com/digestive-system/gastrointestinal-parasites-of-ruminants/overview-of-gastrointestinal-parasites-of-ruminants
  "Allow pastures to rest for 3–6 months (depending on the climate) between grazings."
- **[Worm-model]** Walker, Evans, Rose Vineer, van Wyk, Morgan and others, Journal of Applied Ecology, 2018, doi
  10.1111/1365-2664.13083, Table 1 (barber's pole worm, formulas from Rose et al. 2015). Read through Europe PMC.
- **[Tonga]** Barger et al., Veterinary Parasitology 53, 1994. **Summary only.** "short survival on pasture (3-7
  weeks)" A Fiji study (Banks et al. 1990, **summary only**) found larvae gone within 9 weeks.
- **[Horse-worms]** Controlling Common Internal Parasites of the Horse. Oklahoma State Extension, March 2017.
  https://extension.okstate.edu/fact-sheets/controlling-common-internal-parasites-of-the-horse.html "Grazing
  ruminants in rotation with horses will reduce parasites in the horses."
- **[Horse-cattle]** Forteau et al., animal (Cambridge), 44 French farms. **Summary only.**
  https://www.cambridge.org/core/product/01AE4E64D7B28AA783806B08421C4308/core-reader "young horses grazed with
  cattle had 50% fewer strongyle eggs excreted in their faeces than horses grazed in equine-only pastures"
- **[Pig-worms]** Overview of Gastrointestinal Parasites of Pigs. Merck (H. D. S. Walden), Oct 2026.
  https://www.merckvetmanual.com/digestive-system/gastrointestinal-parasites-of-pigs/overview-of-gastrointestinal-parasites-of-pigs
- **[BC-graze]** Grazing Management Guide 10, Multispecies Grazing. British Columbia, March 2026.
  https://www2.gov.bc.ca/assets/gov/farming-natural-resources-and-industry/agriculture-and-seafood/agricultural-land-and-environment/biodiversity/grazing-management-guide/10_-_multispecies_grazing.pdf
  "the mixing of poultry and pigs should be avoided"
- **[UMN-graze]** Multi-species grazing. University of Minnesota Extension, no date found.
  https://extension.umn.edu/pasture-management-and-grazing/multi-species-grazing "Cows may attack lambs as they
  are born."
- **[SARE]** Profitable Poultry, 2012. US Sustainable Agriculture Research and Education.
  https://www.sare.org/publications/profitable-poultry/environmental-benefits-2/ "A flock of laying hens, run two
  to three days behind cattle herds, peck and scratch apart the cow patties"
- **[Broiler-trial]** Animals (MDPI), 2020, PMC7766460. **Summary only.** "Broilers were never observed foraging in
  pats."
- **[Donkey-guard]** Guidelines for using donkeys as guard animals with sheep. Ontario, updated November 05, 2026.
  https://www.ontario.ca/page/guidelines-using-donkeys-guard-animals-sheep "some donkeys may behave as if the lambs
  are intruders"

**Homes, water, people and quarantine**

- **[Q-fever]** BMC Infectious Diseases 10:69, 2010.
  https://bmcinfectdis.biomedcentral.com/articles/10.1186/1471-2334-10-69
- **[Goat-farms]** More pneumonia near goat farms, bacteria may explain why. RIVM (Netherlands), 4 Feb 2025.
  https://www.rivm.nl/en/news/more-pneumonia-near-goat-farms-bacteria-may-explain-why
- **[Ecoli-fields]** E. coli O157 Guidance, Recreational and Commercial Use of Animal Pasture. Aberdeenshire
  Council, no date (cites a 2001 report).
  https://www.aberdeenshire.gov.uk/media/7327/market_ecoli_0157_guidance.pdf "Remove animals from field for 3 weeks
  prior to use"
- **[Planning-400]** The Town and Country Planning (General Permitted Development) (England) Order 2015, Schedule 2,
  Part 6. https://www.legislation.gov.uk/uksi/2015/596/schedule/2/part/6 "within 400 metres of the curtilage of a
  protected building"
- **[Farm-permit]** Intensive farming risk assessment for your environmental permit. Environment Agency, updated 16
  December 2026.
  https://www.gov.uk/guidance/intensive-farming-risk-assessment-for-your-environmental-permit "there are receptors
  within 400 metres of the site boundary"
- **[Water-rules]** Rules for farmers and land managers to prevent water pollution. UK Government, updated 4
  February 2026. https://www.gov.uk/guidance/rules-for-farmers-and-land-managers-to-prevent-water-pollution
- **[Bees-TX]** Setting Up Your Apiary. Texas A&M AgriLife, July 2025.
  https://bexar-tx.tamu.edu/wp-content/uploads/sites/3/2026/01/setting-up-your-apiary-1.pdf
- **[Quarantine-SRUC]** Quarantine: why and how long? SRUC, no date found.
  https://www.sruc.ac.uk/veterinary-surveillance-blog/quarantine-why-and-how-long/
- **[Quarantine-SRUC2]** Quarantine for Bought in Stock. SAC Consulting, no date found.
  https://www.sruc.ac.uk/all-sac-consulting-news-posts/quarantine-for-bought-in-stock/
- **[Quarantine-NADIS]** Biosecurity on Sheep Farms. NADIS, reviewed 2017.
  https://nadis.org.uk/disease-a-z/sheep/biosecurity-on-sheep-farms/
- **[Goats-AL]** Biosecurity & Disease Prevention in Dairy Goats, ANR-2492. Alabama Extension, July 2021.
  https://www.aces.edu/blog/topics/farming/biosecurity-disease-prevention-in-dairy-goats/
- **[US-import]** US Code of Federal Regulations, title 9, sections 93.209 (poultry), 93.308 (horses), 93.411
  (ruminants), 93.510 (pigs), as shown by Cornell's Legal Information Institute.
  https://www.law.cornell.edu/cfr/text/9/93.411
- **[Standstill]** Moving pigs: what keepers need to know, UK Government, 10 October 2023,
  https://www.gov.uk/guidance/moving-pigs-what-keepers-need-to-know ; 6 day standstill rule, Welsh Government,
  https://gov.wales/6-day-standstill-rule-6dss

**Welfare standards**

- **[Hens]** RSPCA welfare standards for laying hens, July 2025.
  https://www.rspca.org.uk/documents/d/rspca/rspca-welfare-standards-for-laying-hens
- **[Turkeys]** RSPCA welfare standards for turkeys, August 2026.
  https://science.rspca.org.uk/documents/d/science/turkeys_welfare_standards_2026_web
- **[Ducks]** RSPCA duck welfare standards, June 2023.
  https://science.rspca.org.uk/documents/d/science/rspca-duck-welfare-standards-2023
- **[EU-range]** Regulation (EC) 543/2008, Annex V. https://www.legislation.gov.uk/eur/2008/543/annex/V
- **[Beef]** RSPCA welfare standards for beef cattle, August 2026.
  https://science.rspca.org.uk/documents/d/science/beef_cattle_welfare_standards_2026_web
- **[Sheep-RSPCA]** RSPCA comparison of sheep standards, 2023.
  https://science.rspca.org.uk/documents/d/science/sheep-standards-comparisons-v2023-251024
- **[Sheep-code]** Code of recommendations for the welfare of livestock: sheep. Defra (UK).
  https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/1132088/Code_of_recommendations_for_the_welfare_of_livestock_-_sheep.pdf
- **[Goat-code]** Code of Practice for the Care and Handling of Goats. National Farm Animal Care Council, Canada.
  https://www.nfacc.ca/goats-code-of-practice
- **[Pig-code]** Code of Practice for the Welfare of Pigs. Defra (UK), 2020.
  https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/908108/code-practice-welfare-pigs.pdf
- **[Pigs-outdoors]** Report on the Welfare of Pigs Kept Outdoors. Farm Animal Welfare Council (UK).
  https://assets.publishing.service.gov.uk/media/5a7e0dc8e5274a2e87daf3ed/FAWC_report_on_the_welfare_of_pigs_kept_oudoors.pdf
- **[Horses]** Code of practice for the welfare of horses, ponies, donkeys and their hybrids. Defra (UK), Dec 2017.
  https://assets.publishing.service.gov.uk/media/5ad4b5f5e5274a76c13dfb33/horses-welfare-codes-of-practice-april2018.pdf
- **[Rabbits-birds]**, **[Rabbits-space]** Rabbit Welfare Association & Fund: Keeping rabbits with birds (Winter
  2020), https://rabbitwelfare.co.uk/keeping-rabbits-with-birds/ "we recommend that rabbits are not housed with
  poultry species"; Space recommendations (no date found), https://rabbitwelfare.co.uk/space-recommendations
- **[Trout]** RSPCA comparison of trout standards, 2025.
  https://science.rspca.org.uk/documents/d/science/trout-standards-comparisons-v2025-160425
- **[Tilapia]** Frontiers in Veterinary Science, 2025.
  https://www.frontiersin.org/articles/10.3389/fvets.2025.1567984/full
- **[Carp]** Cyprinus carpio, cultured species fact sheet. FAO.
  https://www.fao.org/fishery/docs/CDrom/aquaculture/I1129m/file/en/en_commoncarp.htm
- **[Fish-farming]** A Review of Integrated Livestock-Fowl-Fish Farming Systems. M. N. Delmendo, FAO.
  https://www.fao.org/4/ac361e/AC361E03.htm ; Integrated livestock-fish farming systems, Little and Edwards, FAO,
  2003. https://www.fao.org/4/Y5098E/Y5098E00.htm
