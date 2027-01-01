# What a strong server costs in each part of the world, and how many people it holds (read 2027-01-01)

The operator, 2027-01-01: "We should also plan for at least one max tier dedicated server on whichever host. We could even set the price for the hosts in different regions so people in Japan can be like, oh, a japanese server is $2,000/month. Each server holds X people so we'd need X servers for X people."

Nothing is being bought. Prices were read from the hosts' own pages on 2027-01-01, without an account. The same numbers, for the Donate page: [`data/donate/servers.json`](../../../../data/donate/servers.json) (it lies in `data/` because only that folder ships with the app). Which one machine suits us best was looked at on 2026-12-24 and 25; this is the same question for the whole world.

## The short answer

- **Today one server holds about 1,400 people at the same moment**, and that is measured. A machine with 64 cores holds no more than one with 16 as far as we know: nothing above 3 cores and 2,800 people has been tested.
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

**What a machine of 16 or 64 cores does today:** it runs one world, and about 1,400 people is what we can promise of it. It may well carry more when they are spread over the ring, but nobody has measured that.

**What is missing before a large one can be filled:**

1. A test crowd from several computers. The one we have was itself full at 2,200 to 2,500 people.
2. Whatever still takes its turn for the whole world or goes through the one database: arriving, leaving, building, trading, the crew.
3. Several ships on one machine, so that no place has to hold everybody. Two servers on one computer can be started by hand today, each with its own port, folder and address, but that was never tested with a crowd, and each would have its own accounts.
4. Moving from one ship to another ([crowd-simulation.md](../../../design/crowd-simulation.md)).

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

Euro and rand were turned into dollars at the European Central Bank's rates of 2026-12-31 (1 EUR = 1.0585 USD = 19.1336 ZAR).

## Sources, read 2027-01-01

- OVHcloud: <https://us.ovhcloud.com/bare-metal/prices/>, <https://www.ovhcloud.com/asia/bare-metal/prices/>, <https://www.ovhcloud.com/en-ie/bare-metal/prices/>; the public price list (`/v1/order/catalog/public/baremetalServers`) and stock (`/v1/dedicated/server/datacenter/availabilities`) at api.us.ovhcloud.com, ca.api.ovh.com and eu.api.ovh.com
- Latitude.sh: <https://www.latitude.sh/pricing>, <https://www.latitude.sh/pricing/networking>
- Cherry Servers: <https://www.cherryservers.com/pricing/dedicated-servers/amd-epyc-9575f?billing=37>, <https://www.cherryservers.com/pricing/dedicated-servers/amd-epyc-9275f?billing=37>, <https://www.cherryservers.com/network>
- DataPacket: <https://www.datapacket.com/server-configuration> (with each region and city), <https://www.datapacket.com/faq>
- xneelo: <https://xneelo.co.za/dedicated-servers/>, <https://xneelo.co.za/legal/acceptable-use-policy/>
- European Central Bank: <https://www.ecb.europa.eu/stats/eurofxref/eurofxref-daily.xml>
