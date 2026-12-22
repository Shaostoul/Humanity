# May the numbers of Earth's real market (prices and yearly production) ship in `data/`, which is CC0?

**Researched 2026-12-21** (every source below was read on 21 December 2026, Pacific time, unless it
says it was carried from an earlier finding).

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** What it says the project should do is marked as a judgement
call.

## The question

The operator asked for "real market data on things like steel and milk and automobiles and
everything". `data/market/earth.json` holds 101 such numbers for 38 goods, each with its source,
address and the day it was read. `data/` ships under CC0 with every copy of the app. May these
numbers ship there, and what must stay out?

## Short answer

- **Yes, for the numbers taken.** Each is one figure a year: a fact, which United States copyright
  does not cover (finding 1). 99 of the 101 were read in publications of the US federal government,
  which are in the public domain besides (findings 2 and 3).
- **The other two, the average price of a new car and of a new light truck, come from a book with no
  stated licence** (finding 4). Two figures are cited as facts, with credit; its tables are not
  copied. The source registry marks it `licence: unknown`, `use: facts`.
- **Some of the prices the USGS prints were gathered by companies** (Platts, the London Metal
  Exchange, Engelhard, Benchmark Mineral Intelligence). One yearly average per metal, as the USGS
  published it, is taken; no company's own price list or series is (finding 5, a judgement).
- **Left out on purpose:** the World Bank's price sheet and FAO's statistics (both CC BY 4.0 with
  terms added, finding 6), FRED, the vehicle makers' association OICA, and anything behind a key or
  a robots.txt that refuses this reader (finding 7). A number missing for that reason is shown as
  missing, never filled in from memory.

## Findings

### 1. One figure is a fact

- Source: *Feist Publications, Inc. v. Rural Telephone Service Co.*, 499 U.S. 340 (1991), read and
  quoted in [2026-12-13-device-settings-formats.md](2026-12-13-device-settings-formats.md), finding
  12 (carried, not read again): facts are not copyrightable, and a compilation's protection covers
  only its original selection and arrangement.
- What it means here: "the world mined 23 million tonnes of copper in 2025" may be restated by
  anyone. Which goods are listed, how they are grouped, the units and the words beside them are the
  project's own, so no source's selection or arrangement is copied.
- **Not covered by this:** the European Union gives a database's maker a separate right against
  taking a substantial part of it. That was not researched here. One figure per good per year is
  taken from each source, and the sources that are databases (the EIA's, the USDA's) are the US
  government's.

### 2. Works of the US federal government are in the public domain

- Source: 17 U.S.C. 105(a), https://www.law.cornell.edu/uscode/text/17/105: "Copyright protection
  under this title is not available for any work of the United States Government, but the United
  States Government is not precluded from receiving and holding copyrights transferred to it by
  assignment, bequest, or otherwise."
- This covers the Geological Survey (USGS), the Energy Information Administration (EIA), the
  Department of Agriculture's Economic Research Service and Foreign Agricultural Service, and the
  Census Bureau.

### 3. What the agencies themselves say

- **EIA**, https://www.eia.gov/about/copyrights_reuse.php: "U.S. government publications are in the
  public domain and are not subject to copyright protection. You may use and/or distribute any of
  our data, files, databases, reports, graphs, charts, and other information products that are on our
  website or that you receive through our email distribution service. However, if you use or
  reproduce any of our information products, you should use an acknowledgment, which includes the
  publication date, such as: "Source: U.S. Energy Information Administration (Oct 2008).""
- **USGS**, Mineral Commodity Summaries 2026, front matter
  (https://pubs.usgs.gov/periodicals/mcs2026/mcs2026.pdf): "Although this report is in the public
  domain, permission must be secured from the individual copyright owners to reproduce any
  copyrighted material contained within this report."
- **Federal Reserve Board**, https://www.federalreserve.gov/disclaimer.htm: "Unless otherwise
  indicated, information on Board's website is in the public domain and may be copied and distributed
  without permission. Please cite to the Board as the source of the information." Two numbers are
  taken from its G.17 release, Table 3 (the cars and light trucks put together in the United States in
  2025). The Board says elsewhere that the monthly counts behind its seasonal factors come from
  "Ward's Communications", a company; what is taken is the Board's own published yearly average, a
  fact (finding 1), never the company's series.
- **Census Bureau:** no copyright statement was found on the two policy pages opened (its citation
  page and its open data page). Rests on findings 1 and 2.
- **USDA:** www.usda.gov and www.fas.usda.gov answered 403 to a request for their robots.txt, so no
  statement of theirs was read. Rests on findings 1 and 2.

### 4. The Transportation Energy Data Book states no licence

- Source: https://tedb.ornl.gov/ (Edition 41), its citation page and Tables 10.10 and 10.11. The
  site names no licence or terms of its own. It is written at Oak Ridge National Laboratory, which a
  contractor (UT-Battelle) runs for the Department of Energy, and a contractor's work is not
  automatically a work of the United States Government.
- Table 10.10 credits its prices to the "U.S. Department of Commerce, Bureau of Economic Analysis,
  Average Transaction Price per New Car"; Table 10.11 credits the Bureau of Economic Analysis and
  "Ward's Communications". The bureau's own table was not reachable: apps.bea.gov's robots.txt does
  not allow the folder it is in.
- Two figures are taken as facts (finding 1).

### 5. Prices that companies gather and the USGS prints (a judgement)

- The USGS names its price sources in footnotes: S&P Global Platts Metals Week (cobalt, tin, the
  platinum group), the London Metal Exchange (nickel), Engelhard (gold, platinum group), Benchmark
  Mineral Intelligence (lithium).
- Those companies sell detailed daily prices. What is taken is the USGS's one yearly average for
  each metal, usually rounded by it and marked as its own estimate for 2025.
- **Judgement:** that is a published fact, not a copy of anyone's price list. Do not extend it: no
  monthly or daily series from any of those companies, through the USGS or anywhere else, without a
  new finding.

### 6. Creative Commons sources that were looked at and not used

- **World Bank "Pink Sheet"** (yearly world prices): CC BY 4.0 in its data catalogue, plus terms of
  its own (arbitration, a set form of credit, a warning that some series belong to others).
- **FAO's statistics** (the only true world totals for milk, eggs and potatoes): CC BY 4.0, plus terms
  that limit the purposes of use.
- A CC BY number would need its credit carried in every copy, which CC0 does not promise. They may
  be cited later as facts, one figure at a time, if a number is worth it; that needs its own finding,
  with those terms quoted in full.

### 7. Sources whose terms or robots.txt rule them out

Listed with the day and the answer each gave in
[the source scan](../research/2026-12-21-real-market-data/README.md), section 8. In short: the
Bureau of Labor Statistics and the National Agricultural Statistics Service refuse all automated
reading; ScienceBase, worldsteel and Kelley Blue Book refuse this reader by name; OICA forbids
electronic reproduction; FRED's terms forbid extraction; EIA's API and FAO's need a key.

## What it means for this project

- Every number keeps `source`, `url`, `table` and `read` beside it, and the app shows them. That gives
  the EIA the acknowledgement it asks for, though nothing here legally requires one.
- `data/market/earth.json` stays CC0 with the rest of `data/`.
- A new good is added only from a source this finding covers. Any other source needs its own dated
  finding first.

## What would change this answer

- The USGS, EIA or USDA putting a licence on their releases, or a source moving to a private
  publisher.
- A decision or law giving protection to single figures or, outside the United States, a database
  maker objecting under a right this finding did not research.
- The Board marking Table 3 as someone else's, or a use of more of it than a yearly figure.
