# What a strong server costs in each part of the world, and how many people it holds (read 2027-01-01)

The operator, 2027-01-01: "We should also plan for at least one max tier dedicated server on whichever host. We could even set the price for the hosts in different regions so people in Japan can be like, oh, a japanese server is $2,000/month. Each server holds X people so we'd need X servers for X people."

Nothing is being bought. Prices were read from the hosts' own pages on 2027-01-01, without an account. The same numbers, for the Donate page: [`data/donate/servers.json`](../../../../data/donate/servers.json) (it lies in `data/` because only that folder ships with the app). Which one machine suits us best was looked at on 2026-12-24 and 25; this is the same question for the whole world.

## The short answer

- **Today one server holds about 1,400 people in one place at the same moment**, and that is measured. Spread over their homes all round the ring it was 3,200, on two cores (section 4). More has not been tested.
- **One full mothership**, 32,010 homes with somebody at home in each, would need 36 to 45 cores and a line of 5 Gbit/s. So one machine of 64 cores carries it, with nobody else on it: about $840 to $6,300 a month by region, 3 to 20 cents for each home. An estimate, and not before the work in section 4 is done.
- **So the middle machine is the one to plan with today**: $206 to $941 a month by region with its traffic, or 15 to 67 cents a person.
- **Tokyo:** $1,446 a month for 64 cores, which is enough for the 1,400 of today. With the traffic of a full house once the rest is built, about $1,950, if the host's lowest price for traffic holds there (not confirmed). So the operator's example of $2,000 was close.
- **Traffic, not the machine, makes Asia, Australia and South America dear.** In North America, Europe and at the South African host it is in the price. For OVHcloud's machines in Mumbai, Singapore and Sydney, and the middle one in São Paulo, the traffic of a full house would cost about two to three and a half times the machine.
- **When the rest is built**, a machine could hold some 400 people for each core: 4 to 33 cents a person for the middle and the strong ones, São Paulo's strong one 48. That is an estimate, and the card must say so.

## 1. Prices

A month, in the host's own currency, with two disks. "Few" and "no" are the stock the host showed that day.

| City | Host and machine | Cores | Memory | Line and traffic in the price | A month | Set-up, once | In stock |
|---|---|---|---|---|---|---|---|
| Hillsboro, Oregon | OVHcloud ADVANCE-4 | 16 | 64 GB | 3 Gbit/s, unlimited | $325 | 325 | few |
| Hillsboro, Oregon | OVHcloud Scale-a5 | 64 | 128 GB | 5 Gbit/s, unlimited | $1,012 | 842 | yes |
| Vint Hill, Virginia | OVHcloud ADVANCE-4 | 16 | 64 GB | 3 Gbit/s, unlimited | $325 | 325 | few |
| Vint Hill, Virginia | OVHcloud SCALE-a5 | 64 | 128 GB | 5 Gbit/s, unlimited | $1,213 | 1043 | no |
| São Paulo | Latitude.sh f4.metal.small | 12 | 96 GB | 10 Gbit/s, 20 TB | $540 | not said | few |
| São Paulo | Latitude.sh rs4.metal.large | 32 | 768 GB | 100 Gbit/s, 20 TB | $3,205 | not said | few |
| Frankfurt | OVHcloud GAME-2 | 16 | 64 GB | 1 Gbit/s, unlimited | EUR 313.99 ($332) | 313.99 | few |
| Frankfurt | OVHcloud Scale-a5 | 64 | 128 GB | 5 Gbit/s, unlimited | EUR 791.99 ($838) | 659.99 | yes |
| Johannesburg | xneelo TruServ Commerce 4310 | 12 | 64 GB | 1 Gbit/s, unlimited | R3,725 ($206) | 895 | not said |
| Johannesburg | DataPacket EPYC 9555 | 64 | 192 GB | not published | $2,132 | not said | not said |
| Mumbai | OVHcloud ADVANCE-4 | 16 | 64 GB | 1 Gbit/s, 25 TB | $325 | 325 | yes |
| Mumbai | OVHcloud Scale-a5 | 64 | 128 GB | 1 Gbit/s, 25 TB | $998 | 842 | yes |
| Singapore | OVHcloud ADVANCE-4 | 16 | 64 GB | 1 Gbit/s, 25 TB | $383 | 383 | yes |
| Singapore | Cherry Servers AMD EPYC 9575F | 64 | 384 GB | 10 Gbit/s, 100 TB | $1,445.57 | not said | yes |
| Tokyo | Cherry Servers AMD EPYC 9275F | 24 | 384 GB | 10 Gbit/s, 100 TB | $940.53 | not said | yes |
| Tokyo | Cherry Servers AMD EPYC 9575F | 64 | 384 GB | 10 Gbit/s, 100 TB | $1,445.57 | not said | yes |
| Sydney | OVHcloud ADVANCE-4 | 16 | 64 GB | 1 Gbit/s, 25 TB | $325 | 325 | yes |
| Sydney | OVHcloud SCALE-a4 | 48 | 128 GB | 1 Gbit/s, 25 TB | $1,075 | 919 | yes |

- **Tax:** OVHcloud's prices are without it. xneelo's and Latitude.sh's pages say that it is in the price. Cherry Servers and DataPacket: not found.
- **Protection against floods of requests** is in the price at OVHcloud, Cherry Servers, DataPacket and xneelo by their own pages. Latitude.sh lists it as a product; whether it costs more was not found. None of it was tried against a game.
- **OVHcloud in Asia, India and Australia:** the smallest line carries 25 TB a month. Unlimited traffic costs $447 to $472 more at 1 Gbit/s, $894 to $944 at 2, $3,540 at 6 and $5,900 at 10 (the last two only on the Scale machines).
- **Latitude.sh:** 20 TB are free; each further TB is $5.40 in Brazil, Japan, Singapore and Australia, $1.25 in the United States, Canada and Europe.
- **Cherry Servers:** 100 TB are free, then "from $0.5/TB". Whether Tokyo and Singapore have that lowest price was **not confirmed**; it has to be asked before anybody counts on it. Paid by the year, the 64 cores are $1,229 a month instead of $1,446.
- **DataPacket** has the same machines in eight of our nine regions (not India), but publishes no price for traffic. Without traffic, 16 cores and 64 GB: Seattle, Los Angeles and New York $501, Frankfurt $525, Tokyo and Singapore $646, Sydney $716, São Paulo $754, Johannesburg $942. 64 cores and 192 GB: New York $1,319, Tokyo and Singapore $1,451, Sydney $1,521, São Paulo $1,734, Johannesburg $2,132.
- **xneelo (South Africa)** has no traffic limit, but its rules allow it to slow a line whose traffic is far above the usual, and a service that forwards traffic between people needs its written approval. Our server does some of that for calls, so ask first. Its processor is also older and slower than the others.
- **Sold out or short that day:** OVHcloud's 64 cores in Virginia (32 cores at $973 and 128 at $1,572 with disks were there) and in Singapore (48 cores at $985 were there); Latitude.sh's 16 cores in São Paulo ($796) and Tokyo ($715).
- **Not read:** Rackzar (Johannesburg) refused the reader, and was left alone. Sakura Internet, a Japanese host: the addresses tried did not exist.
- OVHcloud's numbers are from its public price list, the one its order page reads, compared with its pages. A card on a page shows the cheapest place, which can be lower than the city meant here.

### Two more, which the operator looked at

The operator, 2027-01-01, asked about these two. Both stand in the United States, and neither host has machines elsewhere.

| Host and machine | Cores | Memory | Line | The first year | After it | People today | *Once built, an ESTIMATE* |
|---|---|---|---|---|---|---|---|
| DreamHost, Enhanced, 480 GB of disk | 12 | 64 GB | **not published** | $349 by the month, or $289 a month paid by the year | **not published** for this one; its smaller one goes from $119.99 to $165 | 1,400 | 4,800 by its cores, 3,800 if its line is 1 Gbit/s |
| Namecheap, 2 x EPYC 7313, 7.7 TB of disk | 32 | 128 GB | 1 Gbit/s | $170.24 a month, $2,042.93 paid at once | $283.74 a month, $3,404.88 a year | 1,400 | 3,800 |

- **Is the line the limit at Namecheap? For the estimate, yes.** Its 32 cores would carry 12,800 people, a line of 1 Gbit/s 3,800: two thirds of the cores would
  have nothing to do. Today, no: what we promise, 1,400 people in one place, fits through 1 Gbit/s and needs 3 cores on either machine.
- **Neither holds one full mothership** (section 4): that needs 36 to 45 cores and a line of 5 Gbit/s. With everybody spread over their homes, half of 1 Gbit/s is enough
  for some 8,900 of them.
- **For a person, once built:** Namecheap 4.5 cents in the first year and 7.5 after it. OVHcloud's 16 cores in the same region, $325 with 3 Gbit/s, are 5 cents and stay so,
  and carry 6,400. So the cheap first year buys cores that the line can't use.
- **To ask before anybody rents either:** whether any port may be used, UDP too (calls need it), and what "protection" does to a game; at DreamHost also the line's speed, which
  processor it is, and the price after the first term. DreamHost's traffic has no limit, but it may slow a server down while it looks at an unusual rise.
- **How they were read.** DreamHost: its own page, with each choice of memory, disk and term pressed. Namecheap's page refuses to be read by a program, so it was left alone: its
  numbers are the operator's own reading, and a [list of such servers](https://www.cloudspress.com/best/amd-epyc-dedicated-servers/) has the same two prices. That its
  servers stand in Phoenix is what a search shows of its own page.

## 2. People

**Measured** ([flood-defense.md](../../../design/flood-defense.md), sections 14, 21 and 22). The server ran on GitHub's shared 4-core machines, with test walkers that all keep moving, which is harder than real people.

| What | Cores used | Result |
|---|---|---|
| 200 in one square | 0.36 | 17.2 Mbit/s, 309 MB |
| 400 in one square | 1.03 | 52.4 Mbit/s, 793 MB |
| 1,400 in one square | 3 | the slowest 1 of 100 positions 116 to 198 ms old |
| 2,500 came to one square | 3 | the server let 2,003 in by itself and kept the others in line; the slowest 1 of 100 positions 290 ms old |
| 2,200 spread over their homes | 2 to 3 | the slowest 1 of 100 positions 275 to 282 ms old |
| up to 2,800 | | everybody got in, nobody was put out, positions came later |

**The server already uses every core it finds**, since 2026-12-26 (`src/relay/cores.rs`). The belief that it uses one is from before that day. What limits it now:

- **In one crowd everybody sees everybody**, so the work grows with the square of the people: four times the cores carry twice the crowd.
- **The line.** 1,000 people in one square need 256 Mbit/s, 1,800 need 741. So 1,400 fit on a line of 1 Gbit/s, and not many more in one place.
  *Since later the same day* each person is sent the nearest thousand, the near ones often (flood-defense.md section 27): 3,180 in one square took 216 Mbit/s, 340 at their
  most, on two cores. A line of 1 Gbit/s then carries some 4,700 in one place. The prices for each person above and below still go by the older measure.

**What a machine of 16 or 64 cores does today:** it runs one world, and about 1,400 people in one place is what we can promise of it. Spread over a whole ring, 3,200 were measured on 2 cores (section 4).

**What is missing before a large one can be filled:**

1. A test crowd from several computers. The one we have was itself full at 2,200 to 2,500 people.
2. Whatever still takes its turn for the whole world or goes through the one database: arriving, leaving, building, trading, the crew.
3. Moving from one ship to another ([crowd-simulation.md](../../../design/crowd-simulation.md)), once there are more people than one ship has homes.

**Several ships on one machine are not needed for that.** One ship uses every core there is, so one big machine is filled by one big ship. (This page said otherwise when it was first written.)

## 3. Dollars for each person

Both columns count the machine and the traffic of a house that is **full day and night**, which no house is. Set-up and tax are not in them. One person, in a crowd of 400, is sent 0.13 Mbit/s: 43 GB a month.

| City | Machine | **Today** (1,400 people, measured): a month | a person | *Once built, an ESTIMATE:* people | a month | a person |
|---|---|---|---|---|---|---|
| Hillsboro, Oregon | middle, 16 cores | $325 | $0.23 | 6,400 | $325 at 3 Gbit/s | $0.05 |
| Hillsboro, Oregon | strong, 64 cores | $1,012 | $0.72 | 19,000 | $1,012 at 5 Gbit/s | $0.05 |
| Vint Hill, Virginia | middle, 16 cores | $325 | $0.23 | 6,400 | $325 at 3 Gbit/s | $0.05 |
| Vint Hill, Virginia | strong, 64 cores | $1,213 | $0.87 | 19,000 | $1,213 at 5 Gbit/s | $0.06 |
| São Paulo | middle, 12 cores | $810 | $0.58 | 4,800 | $1,566 at 10 Gbit/s | $0.33 |
| São Paulo | strong, 32 cores | $3,475 | $2.48 | 12,800 | $6,121 at 100 Gbit/s | $0.48 |
| Frankfurt | middle, 16 cores | $332 | $0.24 | 3,800 | $332 at 1 Gbit/s | $0.09 |
| Frankfurt | strong, 64 cores | $838 | $0.60 | 19,000 | $838 at 5 Gbit/s | $0.04 |
| Johannesburg | middle, 12 cores | $206 | $0.15 | 3,800 | $206 at 1 Gbit/s | $0.05 |
| Johannesburg | strong, 64 cores | not published | not known | not known | not published | not known |
| Mumbai | middle, 16 cores | $549 | $0.39 | 6,400 | $1,219 at 2 Gbit/s | $0.19 |
| Mumbai | strong, 64 cores | $1,234 | $0.88 | 22,900 | $4,538 at 6 Gbit/s | $0.20 |
| Singapore | middle, 16 cores | $619 | $0.44 | 6,400 | $1,327 at 2 Gbit/s | $0.21 |
| Singapore | strong, 64 cores | $1,446 | $1.03 | 25,600 | $1,951 at 10 Gbit/s | $0.08 |
| Tokyo | middle, 24 cores | $941 | $0.67 | 9,600 | $1,101 at 10 Gbit/s | $0.11 |
| Tokyo | strong, 64 cores | $1,446 | $1.03 | 25,600 | $1,951 at 10 Gbit/s | $0.08 |
| Sydney | middle, 16 cores | $549 | $0.39 | 6,400 | $1,219 at 2 Gbit/s | $0.19 |
| Sydney | strong, 48 cores | $1,311 | $0.94 | 15,200 | $3,435 at 4 Gbit/s | $0.23 |

**How the estimate is made:** 400 people for each core, which is what one core carried in one crowd; the line never more than half full on average, because it fills in moments long before its average does; 2 MB of memory a person. Of the lines a host sells, the one that is cheapest for each person. Where the line is the limit, the people are fewer than the cores would carry. If everybody stood in one single square, the traffic would be two to three times as much, and far fewer would fit.

**How many servers for how many people at the same moment:** today one for every 1,400, so 10,000 people need 8, each a world of its own. Once built, by the estimate, 2 of 16 cores or 1 of 64.

**For the card:** "at the same moment" belongs beside every number of people. Members are many more than that, but we have no measured number of our own for how many, so none is given.

## 4. One full mothership

The operator, 2027-01-01: "Well, we're not running a single ship at full human player capacity. But, what if we do? The mothership with mostly human players would be crazy."

**Two numbers that must not be mixed up:**

| | People |
|---|---|
| Homes on the ship, one person each (two rings of 16,005) | 32,010 |
| of them open to be lived in today (the ring is built out step by step) | 3,003 |
| At the same moment, if one in ten home owners is online | 3,201 |
| At the same moment, if every one of them is | 32,010 |

One in ten is an assumption, not a measurement of ours. A home stays its owner's while they are away, so a ship is "full" of homes long before it is full of people.

**What the ship needs then:**

| | 3,201 at the same moment | 32,010 at the same moment | Where from |
|---|---|---|---|
| People for each km of a ring | 110 | 1,100 | 14.6 km round |
| Cores | 2, and 4 to have room | 36 quick ones, 45 slower ones | measured: some 1,700 people a core where one home in ten is full, some 900 where all are; moving the people took a slower machine a fifth longer |
| Memory | 2 to 3 GB | 16 to 32 GB | 0.5 to 1 MB each, measured |
| Line, on average | 0.2 Gbit/s | 1.8 Gbit/s | 7 KB/s each, measured at 1,100 a km |
| Line to plan for | 2 Gbit/s | 5 Gbit/s | everybody of the 3,201 in one square takes 1.1 |
| One chat channel that everybody reads, on top | 0.03 Gbit/s | about 2.5 Gbit/s | measured with 3,200, where some 2.4 lines a second were written; ten times the people write ten times as much to ten times as many |
| Traffic a month, day and night | 59 TB | 589 TB | |
| Time to let everybody in | 4 minutes | 35 minutes | some 16 a second |

Adding up the stretches of the ring like this is right for walking, because each stretch of 300 m is worked on by itself. It is **not** right for what the whole ship does in one place: the world's one lock, the database, and a chat channel that everybody reads. Until 2027-01-01 the lock alone would have stopped a full ship; its largest parts are fixed, and the rest is listed in [flood-defense.md, section 26](../../../design/flood-defense.md).

**What it costs**, one machine with the whole ship on it. An estimate:

| City | Machine | Line | Everybody online day and night: a month | for each home | One in ten online: a month | for each person online |
|---|---|---|---|---|---|---|
| Hillsboro, Oregon | OVHcloud Scale-a5, 64 cores | 5 Gbit/s | $1,012 | $0.03 | $1,012 | $0.32 |
| Vint Hill, Virginia | OVHcloud SCALE-a5, 64 cores | 5 Gbit/s | $1,213 | $0.04 | $1,213 | $0.38 |
| São Paulo | Latitude.sh rs4.metal.large, 32 cores | 100 Gbit/s | $6,283 | $0.20 | $3,421 | $1.07 |
| Frankfurt | OVHcloud Scale-a5, 64 cores | 5 Gbit/s | $838 | $0.03 | $838 | $0.26 |
| Johannesburg | DataPacket EPYC 9555, 64 cores | not published | not published | not known | not published | not known |
| Mumbai | OVHcloud Scale-a5, 64 cores | 6 Gbit/s | $4,538 | $0.14 | $1,942 | $0.61 |
| Singapore | Cherry Servers AMD EPYC 9575F, 64 cores | 10 Gbit/s | $1,691 | $0.05 | $1,446 | $0.45 |
| Tokyo | Cherry Servers AMD EPYC 9575F, 64 cores | 10 Gbit/s | $1,691 | $0.05 | $1,446 | $0.45 |
| Sydney | OVHcloud SCALE-a4, 48 cores | 6 Gbit/s | $4,615 | $0.14 | $2,019 | $0.63 |

- This is the **strongest sensible** machine in each region: one ship would not fill more than 64 cores.
- São Paulo's 32 cores are too few for everybody at once. DataPacket has 64 there for $1,734, without saying what traffic costs. Sydney's 48 may just do.
- Singapore and Tokyo: if the host's lowest price for traffic holds there, not confirmed.
- Mumbai and Sydney: most of it is the line. With one in ten online a line of 2 Gbit/s is enough, and the price is less than half.
- Virginia's 64 cores were sold out that day. 128 cores were there for $1,572.

Euro and rand were turned into dollars at the European Central Bank's rates of 2026-12-31 (1 EUR = 1.0585 USD = 19.1336 ZAR).

## Sources, read 2027-01-01

- OVHcloud: <https://us.ovhcloud.com/bare-metal/prices/>, <https://www.ovhcloud.com/asia/bare-metal/prices/>, <https://www.ovhcloud.com/en-ie/bare-metal/prices/>; the public price list (`/v1/order/catalog/public/baremetalServers`) and stock (`/v1/dedicated/server/datacenter/availabilities`) at api.us.ovhcloud.com, ca.api.ovh.com and eu.api.ovh.com
- Latitude.sh: <https://www.latitude.sh/pricing>, <https://www.latitude.sh/pricing/networking>
- Cherry Servers: <https://www.cherryservers.com/pricing/dedicated-servers/amd-epyc-9575f?billing=37>, <https://www.cherryservers.com/pricing/dedicated-servers/amd-epyc-9275f?billing=37>, <https://www.cherryservers.com/network>
- DataPacket: <https://www.datapacket.com/server-configuration> (with each region and city), <https://www.datapacket.com/faq>
- xneelo: <https://xneelo.co.za/dedicated-servers/>, <https://xneelo.co.za/legal/acceptable-use-policy/>
- European Central Bank: <https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml>
