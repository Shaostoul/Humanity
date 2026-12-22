# Earth's real market: machine-readable sources for prices and production (read 2026-12-21)

The Colony page's rung 2 ([colonies.md](../../../design/colonies.md), section 3.2) shows "Earth's
real market": a price and, where a source gives one, a yearly production figure for a starter set of
goods (staple foods, metals and ores, energy, building materials, vehicles). A later
`scripts/market-data.js` will fetch and parse each source's release on demand, so this scan looks for
what a script needs: an endpoint it may read, the file's format, which row or series holds the
number, how fresh it is, and the licence. It is a record of what was read on 2026-12-21, not a
decision; anything adopted needs its own dated finding in [`../../findings/`](../../findings/README.md).

How to read this scan:

- **robots.txt was read before any other page on every host**, in its own command. A host whose
  robots.txt names ClaudeBot, Claude-User, Claude-Web or anthropic-ai, disallows everything, or
  cannot be read (a 403 or a bot challenge) was not read further and is listed in section 8. curl ran
  with its default user agent throughout.
- **Every number here is parse proof only**: it shows that the endpoint parses, with the URL it was
  read from on 2026-12-21. None of them is meant to be copied into `data/`; the script reads them.
- **Licences**: text written by a US federal agency (public domain) is quoted exactly. Terms written
  by other bodies are copyrighted text, so they are summarised here with one short quote at most;
  their full wording lives at the URL given, read on 2026-12-21, and the finding that adopts a source
  quotes it.
- Downloads went to the session scratchpad (`market-dl/`), not the repo. Nothing downloaded was run.

## 0. What was taken from it (added 2026-12-21, after the scan)

`data/market/earth.json` was filled from sources 1 to 6 below by `scripts/market-data.js`, whose
recipes (`scripts/market-recipes.json`) name the table and row of every number. Reading them turned up
five things this scan did not have:

- **Steel has a price after all.** The Census Bureau's FT-900A supplement, December edition
  (`https://www.census.gov/foreign-trade/Press-Release/steel/steelf_2512.pdf`; robots.txt allows it and
  asks for 3 seconds between requests), gives the year's steel imports in tonnes and in dollars: 2025
  works out at $1,094 a tonne.
- **USDA's country sums are its world totals for crops**: the wheat rows of PSD add up to 843,804
  thousand tonnes, and ERS's own world wheat table prints 843.804 million.
- **October 2025 has no shop prices** (`NA` in the ERS file), so those yearly prices average eleven
  months, and the data says so.
- **Vehicles come from the Federal Reserve (S14), not the EPA (S13)**: the EPA counts vehicles made for
  sale in the United States, many of them built elsewhere, so it does not say what the country makes.
  G.17's Table 3 counts what is put together there, cars and light trucks apart: 1.28 and 8.70 million
  in 2025.
- **Potatoes were left out**: the only price is worked out from a company's scanner data and the only
  world total is FAO's. **Lumber and glass** still have no source.

The licence questions of section 7 are answered in
[the dated finding](../../findings/2026-12-21-real-market-data.md): the World Bank and FAO data are not
used.

## 1. Short answer

1. **Six public-domain US sources cover almost the whole list** (section 6): the USGS Mineral
   Commodity Summaries (metals, ores, cement, aggregates, gypsum: a US price and world production),
   the EIA (all energy: US prices and production from one CSV endpoint, world production from four
   bulk CSVs), USDA FAS PSD Online (world production of grains, soybeans, sugar, coffee, meat, milk),
   USDA ERS (US retail and farm prices: milk, eggs, beef, pork, chicken, potatoes, corn, wheat, rice,
   soybeans, sugar; US eggs and potato production), the EPA Automotive Trends report (US light-vehicle
   production) and the Transportation Energy Data Book's re-publication of BEA's average new-car and
   light-truck prices.
2. **Every source a script can read needs no key**, and all but the MCS publish CSV or XLSX. The MCS
   is PDF only outside ScienceBase (which refuses Claude); `pdftotext -raw` keeps its rows, but
   footnote markers glue onto numbers (section 4), so the script must strip them deliberately.
3. **Uncovered, and why** (section 6.2): world egg production and a true world milk total (only
   FAOSTAT has them; its API needs a key and its bulk host's robots.txt answers 403); lumber price and
   production (BLS, FAOSTAT and the Forest Service's statistics site are all unreadable to a script);
   glass (no source found); a dollar price for raw steel (USGS gives only an index and a scrap price;
   worldsteel refuses Claude); world uranium production; world vehicle production and sales (OICA's
   legal notice forbids electronic reproduction); a retail coffee price.
4. **Licence questions that need a dated finding before any number ships in `data/` (CC0)**: the
   World Bank Pink Sheet (CC BY 4.0 with extra terms), FAOSTAT and the ERS table built from it (CC BY
   4.0 with purpose limits), third-party prices that US agencies reprint (Platts, LME, COMEX,
   Benchmark, ICE, Ward's, Circana), and the Transportation Energy Data Book (a national laboratory
   run by a contractor, no licence statement found). Section 7.

## 2. The hosts, their robots.txt, and what that allowed (read 2026-12-21)

| Host | robots.txt | Used? |
|---|---|---|
| pubs.usgs.gov | `Disallow: /archive/` only | yes (MCS PDFs, directory listing) |
| www.usgs.gov | 403 (CloudFront "Request blocked") | no |
| www.sciencebase.gov | refuses ClaudeBot, anthropic-ai, Claude-Web (known; not re-read) | no; the MCS data release DOI 10.5066/P1WKQ63T redirects there (checked with a HEAD request to doi.org) |
| www.eia.gov | `Allow: /`; disallows `/archive/`, `/cfapps/`, `/reports/`, `/global/` and a few more | yes |
| api.eia.gov | answers `API_KEY_MISSING` JSON with a 403 | no (needs a key) |
| apps.fas.usda.gov | 404 (no file: no rules) | yes (PSD Online) |
| www.ers.usda.gov | `Allow: /`; disallows `/core/`, `/profiles/` | yes |
| www.epa.gov | allows all but admin, search and theme paths | yes |
| www.federalreserve.gov | 404 (no rules) | yes (G.17) |
| tedb.ornl.gov | `Allow: /`, `Disallow: /admin/` | yes |
| www.bea.gov | allows all but admin and search paths | read; the motor-vehicle tables were not found there |
| apps.bea.gov | `Disallow: /`, then allows `/api/`, `/iTable/` and a few others; `/national/` is not allowed | no |
| www.worldbank.org | `Allow: /` with path exceptions | yes (Pink Sheet page, terms) |
| thedocs.worldbank.org | 404 (no rules) | yes (Pink Sheet XLSX) |
| datacatalog.worldbank.org, ddh-openapi.worldbank.org | sitemap only; 404 | yes (licence metadata) |
| data.worldbank.org | Cloudflare challenge (403) | no |
| www.fao.org | allows `/contact-us/terms/` | yes (terms page only) |
| bulks-faostat.fao.org | 403 S3 `AccessDenied` on robots.txt | no |
| faostatservices.fao.org | 404 (no rules); the data API answered 401 "Missing Authorization Header" | no (needs a key) |
| fenixservices.fao.org | 521 | no |
| fred.stlouisfed.org | allows the CSV path; `Crawl-delay: 1` | read; terms rule it out (section 5) |
| oica.net, www.oica.net | allows all but admin and search | read; terms rule it out (section 5) |
| www.law.cornell.edu | allows `/uscode/`; `Crawl-delay: 10` | yes (17 U.S.C. 105) |
| www.coxautoinc.com | allows all but uploads of one month, plugins, search | sitemap only |
| world-nuclear.org | 404 (no rules) | read; the page body is filled by script |
| catalog.data.gov | `Crawl-Delay: 10` | searched; did not return the MCS release |

Refused or unreadable (do not retry): section 8.

## 3. The sources, one by one

Each entry: publisher, machine-readable endpoint, format, how a script picks the number, latest year
and cadence when read, robots, licence.

### S1. USGS Mineral Commodity Summaries 2026 (per-commodity PDFs)

- **Endpoint**: `https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-<commodity>.pdf`. The folder
  `https://pubs.usgs.gov/periodicals/mcs2026/` is a plain directory listing (Apache-style), so a
  script can list the files. Next year's will be `mcs2027`. Commodity names used here: `iron-steel`,
  `iron-ore`, `iron-steel-scrap`, `aluminum`, `copper`, `nickel`, `zinc`, `lead`, `tin`, `gold`,
  `silver`, `platinum-group`, `lithium`, `cobalt`, `cement`, `sand-gravel`, `stone-crushed`, `gypsum`.
  Each is two pages, 110 to 165 KB. There is also `versionHist.txt` (the edition was revised to
  versions 1.1, 1.2 and 1.3 between March and May 2026) and the whole book `mcs2026.pdf` (17.6 MB).
- **Format**: PDF only on this host. The folder holds no CSV or XLSX. The data release that does
  have CSVs (DOI 10.5066/P1WKQ63T, named in the book's front matter) lives on ScienceBase, which
  refuses Claude; www.usgs.gov answers 403; data.gov's catalog search did not return it. **No
  non-ScienceBase CSV of the MCS was found.**
- **Picking**: each PDF has a "Salient Statistics--United States" block with a header row
  `2021 2022 2023 2024 2025e`, then labelled rows (production, price), then a "World ... Production"
  table with a two-year header and a `World total (rounded)` row. Section 4 lists the row per
  commodity and the parsing traps.
- **Latest**: 2025 (estimates, marked `e`) and 2024 (final). Annual; the 2026 edition was "First
  posted online February 6, 2026" (versionHist.txt).
- **Licence** (front matter of `mcs2026.pdf`, page 2, read 2026-12-21): "Although this report is in
  the public domain, permission must be secured from the individual copyright owners to reproduce
  any copyrighted material contained within this report." Several price rows come from third parties
  named in footnotes (S&P Global Platts Metals Week, the LME, COMEX, Engelhard, Benchmark Mineral
  Intelligence for lithium): section 7, question C.

### S2. EIA Monthly Energy Review, CSV per table

- **Endpoint**: `https://www.eia.gov/totalenergy/data/browser/csv.php?tbl=<table>`; the table list is
  `https://www.eia.gov/totalenergy/data/monthly/`. No key.
- **Format**: CSV, long form: `"MSN","YYYYMM","Value","Column_Order","Description","Unit"`. A month
  `13` (`YYYY13`) is the annual value. Values can be `Not Available` or `Not Applicable`.
- **Picking** (series id = MSN; annual row `202513` read 2026-12-21):

  | Table | MSN | What | Unit | 2025 |
  |---|---|---|---|---|
  | T09.04 | `MGUCUUS` | All grades of gasoline, US city average retail price | $/gal incl. taxes | 3.396 |
  | T09.04 | `RUUCUUS` | Unleaded regular gasoline, retail | $/gal incl. taxes | 3.257 |
  | T09.04 | `DFONUUS` | On-highway diesel fuel price | $/gal incl. taxes | 3.66 |
  | T09.08 | `ESTCUUS` | Average price of electricity, all sectors | cents/kWh | 13.63 |
  | T09.08 | `ESRCUUS` | Average price of electricity, residential | cents/kWh | 17.3 |
  | T09.10 | `NGRCUUS`, `NGCGUUS` | Natural gas, residential and citygate | $/thousand ft3 | 15.34, 4.85 |
  | T09.09 | `CLERDUS` | Cost of coal receipts at power plants | $/million Btu | 2.42 |
  | T09.01 | `CODPUUS` | Crude oil domestic first purchase price | $/bbl | 63.41 |
  | T08.02 | `URDPDUS`, `URIMDUS` | Average price of uranium oxide, domestic and imported purchases | $/lb U3O8 | 58.34, 56.8 |
  | T08.02 | `URPRPUS` | US uranium concentrate production | million lb U3O8 | 2.11 |
  | T03.01 | `PAPRPUS` | US crude oil production | thousand bbl/day | 13,661.934 |
  | T04.01 | `NGPRPUS` | US dry natural gas production | billion ft3 | 39,287.583 |
  | T06.01 | `CLPRPUS` | US coal production | thousand short tons | 528,423.418 |
  | T07.01 | `ELETPUS` | US electricity net generation, total | billion kWh | 4,429.502 |

  Monthly rows ran to August, September or October 2026 depending on the table.
- **Latest**: 2025 annual; monthly. Robots: allowed.
- **Licence** (`https://www.eia.gov/about/copyrights_reuse.php`, read 2026-12-21): "U.S. government
  publications are in the public domain and are not subject to copyright protection. You may use
  and/or distribute any of our data, files, databases, reports, graphs, charts, and other information
  products that are on our website or that you receive through our email distribution service." It
  asks for "an acknowledgment, which includes the publication date". Note that `RUUCUUS` and
  `MGUCUUS` are BLS city-average prices that EIA republishes; BLS is also a federal agency.

### S3. EIA spot prices, the "dnav" history pages

- **Endpoints** (annual view): WTI
  `https://www.eia.gov/dnav/pet/hist/LeafHandler.ashx?n=PET&s=RWTC&f=A`, Brent
  `...?n=PET&s=RBRTE&f=A`, Henry Hub `https://www.eia.gov/dnav/ng/hist/rngwhhdA.htm`. Each page links
  an old-format Excel file (`/dnav/pet/hist_xls/RWTCa.xls`, BIFF, "Composite Document File V2"), which
  needs an XLS reader; the HTML table is easier.
- **Format**: HTML table of decades (`2020's`) by `Year-0` to `Year-9`.
- **Picking**: the row whose first cell is the decade, the column for the year's last digit. 2025:
  WTI 65.39 $/bbl, Brent 69.14 $/bbl, Henry Hub 3.52 $/million Btu. The pages said "Release Date:
  12/16/2026 Next Release Date: 12/23/2026" (weekly).
- **Licence**: as S2.

### S4. EIA International Energy Statistics, bulk CSVs

- **Endpoints**: `https://www.eia.gov/international/data/csv/petroleum_annual.csv` (76 MB),
  `coal-prod_annual.csv` (96 MB), `naturalgas_annual.csv` (25 MB), `electricity_annual.csv` (108 MB);
  the list is on `https://www.eia.gov/international/data/` ("Last updated: November 19, 2026"; data
  through 2025). The older data browser URLs under `/international/data/browser/` and
  `/international/data/world/...` answered 404.
- **Format**: CSV, long form: `FIPSCODE,GEOGRAPHY,PRODUCT,ACTIVITY,UNIT,UNIT_DESCRIPTION,FREQUENCY,
  DATE,DATAVALUE_UNROUNDED,SOURCE_NAME,NOTE`, dates like `01-Jan-2025`.
- **Picking**: `FIPSCODE=WW` (`GEOGRAPHY=World`), `ACTIVITY=production`, then PRODUCT and UNIT. 2025:
  `crude oil including lease condensate`, `MBPD` 84,675.5 thousand bbl/day; `dry natural gas`, `BCM`
  4,269.8 billion m3; `coal`, `MT` 8,789,794.8 thousand metric tons; electricity uses
  `ACTIVITY=generation`, `BKWH` 31,827.2 billion kWh. No uranium rows in any of the four files.
- **Licence**: as S2, with a caution printed on the page itself: the data "should not be regarded
  generally as official U.S. government statistics. None of this information is collected by EIA
  through its surveys and all of it is estimated using a variety of methods and sources, including
  government and third-party commercial sources."

### S5. EIA Annual Coal Report, Table 28

- **Endpoint**: `https://www.eia.gov/coal/annual/xls/table28.xlsx` (13 KB), "Average Sales Price of
  Coal by State and Mine Type, 2025 and 2024", dollars per short ton. Release date November 23, 2026.
- **Picking**: row `U.S. Total`, column `Total` under the newest year: 45.18 (2025).
- **Licence**: as S2. Optional: MER T09.09 already gives a coal price, per million Btu.

### S6. USDA FAS Production, Supply and Distribution (PSD Online)

- **Endpoint**: `https://apps.fas.usda.gov/psdonline/downloads/psd_alldata_csv.zip` (10.4 MB, 202 MB
  unzipped; `Last-Modified: Fri, 18 Dec 2026`). Smaller per-group zips are listed by
  `https://apps.fas.usda.gov/PSDOnlineApi/api/downloadableData/getCommodityGroups` (JSON):
  `psd_coffee_csv.zip`, `psd_dairy_csv.zip`, `psd_grains_pulses_csv.zip`, `psd_livestock_csv.zip`,
  `psd_oilseeds_csv.zip`, `psd_poultry_csv.zip`, `psd_sugar_csv.zip` and others, same folder. No key.
- **Format**: CSV: `Commodity_Code,Commodity_Description,Country_Code,Country_Name,Market_Year,
  Calendar_Year,Month,Attribute_ID,Attribute_Description,Unit_ID,Unit_Description,Value`. One row per
  country per market year per attribute; Calendar_Year and Month give the estimate's vintage.
- **Picking**: `Attribute_Description="Production"`, a commodity code, sum over countries. There is
  no "World" row; the EU is one row (`E4`), not its members. Exclude the "(Local)" duplicates
  (`0813101`, `2222001`, `4232001`). The newest market years are projections (wheat to 2026, meat
  and milk to 2027), so take a completed year. Sums for market year 2025, read 2026-12-21:

  | Code | Commodity | Sum | Unit | Rows |
  |---|---|---|---|---|
  | 0410000 | Wheat | 843,804 | 1000 MT | 123 |
  | 0440000 | Corn | 1,334,618 | 1000 MT | 125 |
  | 0422110 | Rice, Milled | 546,872 | 1000 MT | 114 |
  | 2222000 | Oilseed, Soybean | 430,157 | 1000 MT | 67 |
  | 0612000 | Sugar, Centrifugal | 187,118 | 1000 MT | 151 |
  | 0711100 | Coffee, Green | 180,634 | 1000 60 KG BAGS | 93 |
  | 0111000 | Meat, Beef and Veal | 62,315 | 1000 MT CWE | 37 |
  | 0113000 | Meat, Swine | 119,804 | 1000 MT CWE | 31 |
  | 0115000 | Meat, Chicken | 108,371 | 1000 MT | 42 |
  | 0223000 | Dairy, Milk, Fluid | 686,140 | 1000 MT | 18 |

  Grains, soybeans, sugar and coffee cover most of the world's producers; meat and milk cover only
  the countries listed (18 for milk), so a sum is "the countries PSD tracks", not a world total. No
  eggs, no potatoes.
- **Licence**: a US federal work, so 17 U.S.C. 105 (S17). No USDA reuse statement could be read:
  www.usda.gov and www.fas.usda.gov answer 403 to robots.txt.

### S7. USDA ERS Meat Price Spreads: "Retail prices for beef, pork, poultry cuts, eggs, and dairy products"

- **Endpoint**: `https://www.ers.usda.gov/media/5024/retail-prices-for-beef-pork-poultry-cuts-eggs-and-dairy-products.csv`
  (64 KB), linked from `https://www.ers.usda.gov/data-products/meat-price-spreads` ("Last Updated
  12/10/2026 Next Update 1/15/2027"). ERS media numbers can change on update: find the link on the
  product page by its title.
- **Format**: CSV with quoted fields that contain commas (needs a real CSV parser):
  `Year,Month,Month_Number,Data_Item,Value,Units,Source`. A rolling window of about two years
  (November 2024 to November 2026 when read), so the latest full calendar year (2025) is present for
  an annual average of 12 months.
- **Picking** (`Data_Item`; November 2026 values as proof): `Milk, fresh, whole, fortified-gallon
  retail price` 4.187 $/gal (BLS); `Eggs, Grade A large retail price` 2.301 $/dozen (BLS);
  `All uncooked ground beef retail price` 7.088 $/lb; `Chicken, fresh whole retail price` 2.014 $/lb;
  `All pork chops retail price` 4.226 $/lb; `Retail broiler composite` 239.1 cents/lb (ERS).
- **Licence**: 17 U.S.C. 105 (S17); the `Source` column names BLS, AMS or ERS, all federal.

### S8. USDA ERS Feed Grains Yearbook, all years (corn)

- **Endpoint**: `https://www.ers.usda.gov/media/5766/feed-grains-yearbook-tables-all-years.csv`
  (18.9 MB), from `https://www.ers.usda.gov/data-products/feed-grains-database/feed-grains-yearbook-tables`.
  The page says the older custom query and its CSV were discontinued in May 2025.
- **Format**: CSV: `table_group,table_name,commodity_group,commodity,attribute,geography,year,
  frequency,timeperiod,unit,amount`.
- **Picking**: `commodity=Corn`, `attribute=Price received by farmers`, `frequency=Annual`,
  `geography=United States`: marketing year Sep-Aug, $/bushel: 4.16 (2025), 4.60 (2026, a
  projection). US production: `attribute=Production` in "Table 4--Corn: Supply and disappearance",
  million bushels. The newest marketing year is a projection.

### S9. USDA ERS wheat, rice, oil crops and sugar files

Links read on each product page on 2026-12-21; only the sugar file was downloaded.

- Wheat: `https://www.ers.usda.gov/media/5706/wheat-data-all-years.xlsx` (from
  `/data-products/wheat-data`; XLSX only, no CSV link on the page).
- Rice: `https://www.ers.usda.gov/media/5664/us-rough-and-milled-rice-prices-monthly-and-marketing-year.csv`
  and `.../5668/export-prices-for-thailand-vietnam-india-and-pakistan.csv` (from `/data-products/rice-yearbook`).
- Oil crops (soybeans): `https://www.ers.usda.gov/media/5218/all-tables-oil-crops-yearbook.csv`.
- Sugar: `https://www.ers.usda.gov/media/5170/world-us-and-mexican-sugar-and-corn-sweetener-prices.csv`
  (10.9 MB): `Table_number,Table_name,Commodity_desc,Commodity_desc2,...,Year,Year_cat,...,
  Period_cat,...,Attribute_desc,Unit,Value`. Rows with `Year_cat=Calendar` and
  `Period_cat=Calendar year` give the annual price. 2025, US cents per pound: world raw sugar
  (ICE No. 11) 16.971; US raw sugar (No. 16) 35.965; refined sugar, retail (table 6) 102.455. The
  No. 11 and No. 5 rows are ICE futures prices that ERS reprints (section 7, question C).

### S10. USDA ERS Livestock and Meat Domestic Data, machine-readable zip

- **Endpoint**: `https://www.ers.usda.gov/media/5539/livestock-domestic-data-machine-readable-files.zip`
  (0.9 MB), from `/data-products/livestock-and-meat-domestic-data`. Holds
  `Meat-Supply-Disappearance.csv`, `LivestockPrices.csv`, `WholesalePrices.csv` and others.
- **Picking** in `Meat-Supply-Disappearance.csv` (`commodity_desc,attribute_desc,unit_desc,year_id,
  timeperiod_id,timeperiod_desc,amount`; annual rows have `timeperiod_desc` starting `Yr`): 2025 US
  `Eggs and egg products | Total Production` 8,764.994 million dozen; `Beef | Total Production`
  26,071 million lb; `Pork | Total Production` 27,593.4 million lb; `Broiler | Net ready-to-cook
  production` 47,492.8 million lb. Rows are not sorted by year.

### S11. USDA ERS Vegetables and Pulses, machine-readable zip (potatoes)

- **Endpoint**: `https://www.ers.usda.gov/media/5018/vegetables-and-pulses-machine-readable-data.zip`
  (0.46 MB), from `/data-products/vegetables-and-pulses-data/vegetables-and-pulses-yearbook-tables`
  ("Updated: 9/10/2026").
- **Format**: one CSV: `Table,Decade,Year,Item,Commodity,EndUse,PublishValue,Unit,Category,
  GeographicalLevel,Location`.
- **Picking**: US potatoes by use from `Table33_Potatoes` and `Table55*` (million lb, 2025). World
  potatoes from `Table09_WorldVegProduction`, `Location=World`: 8,607.48 million hundredweight
  (2024). That world table is FAOSTAT's: the zip's readme says "FAOStat production lags a year behind
  the current year and is preliminary" and lists FAO among its sources. So the world figure carries
  FAO's terms (section 7, question B), not the public domain.

### S12. USDA ERS Fruit and Vegetable Prices (potato retail price)

- **Endpoint**: `https://www.ers.usda.gov/media/6240/all-vegetables-average-prices-csv-format.csv`
  (7 KB) from `/data-products/fruit-and-vegetable-prices` ("Updated: 12/9/2025").
- **Picking**: `Vegetable=Potatoes`, `Form=Fresh`: `AverageRetailPrice` 0.9215 per pound. The CSV has
  no year column; the page says ERS "calculated average prices at retail stores using 2013, 2016,
  2020, 2022, and 2023 retail scanner data from Circana", so this is a 2023 price, refreshed every
  few years, not yearly.

### S13. EPA Automotive Trends Report (US light-vehicle production)

- **Endpoints**: the report PDF `https://www.epa.gov/system/files/documents/2026-02/420r26001.pdf`
  (2.4 MB, "EPA Automotive Trends Report 2025"), linked from
  `https://www.epa.gov/automotive-trends/download-automotive-trends-report`; per-vehicle CSVs
  `https://www.epa.gov/system/files/other-files/2026-05/model-year-2024-fuel-economy-and-technology-data.csv`
  (1.9 MB) and `...model-year-2024-footprint-data.csv`. The summary data tool on the explore page is
  a Qlik app (edap.epa.gov) with a browser export button: not scriptable.
- **Picking**: `pdftotext -raw` keeps "Table 2.1. Production and Fuel Economy for Model Year
  1975-2025" in two side-by-side column pairs: `1998 14,456 20.1 2024 14,799 27.2`. Production is in
  thousands: model year 2024, 14,799. Model year 2025 is preliminary and has no production figure in
  that table. In the CSV, `Model_Type_Actual_Prod_Vol` repeats across sub-configuration rows; taking
  the first value per manufacturer, model type and compliance category gives 14,802,850, within 0.03%
  of the table, but the table is the safer read.
- **What it counts**: "All data in this report are based on production volumes delivered for sale in
  the U.S. by model year." So imports are in it; it is not US factory output and not calendar-year
  sales.
- **Latest**: model year 2024 final; annual (page "Last updated on May 7, 2026").
- **Licence**: 17 U.S.C. 105 (S17); the data are automakers' compliance submissions to EPA.

### S14. Federal Reserve G.17, Table 3 "Motor Vehicle Assemblies" (US production, calendar year)

- **Endpoint**: `https://www.federalreserve.gov/releases/g17/current/table3.htm` (HTML table,
  "Millions of units, seasonally adjusted annual rate"); `https://www.federalreserve.gov/releases/G17/mvsf.csv`
  holds only the seasonal factors. The Board's Data Download Program
  (`/datadownload/Choose.aspx?rel=g17`) builds CSVs through a form; not tried.
- **Picking**: row `Total`, column `2025 Average`: 10.23 million units (autos 1.28, trucks 8.95).
  "Last Update: December 16, 2026"; monthly.
- **Licence** (`https://www.federalreserve.gov/disclaimer.htm`, read 2026-12-21): "Unless otherwise
  indicated, information on Board's website is in the public domain and may be copied and distributed
  without permission. Please cite to the Board as the source of the information." But the mvsf page
  says the underlying counts come from a company: "The not seasonally adjusted (NSA) data are obtained
  from Ward's Communications". Section 7, question C.

### S15. Transportation Energy Data Book, Edition 41 (average new-vehicle price)

- **Endpoints**: `https://tedb.ornl.gov/downloads/spreadsheets/Table10_10.xlsx` ("Average Price of a
  New Car (Domestic and Import), 1970-2024") and `.../Table10_11.xlsx` ("Average Price of a New
  Light-Duty Truck (Domestic and Import), 1990-2024"); all 267 tables in
  `https://tedb.ornl.gov/downloads/Spreadsheets_Ed_41.zip`. Also tables 3.12, 4.6 and 4.7 (new
  retail vehicle, car and truck sales).
- **Picking**: row whose column B is the year; column I is "Total, current dollars". 2024: new car
  33,342; new light-duty truck 50,170.
- **Sources printed in the sheets**: Table 10.10 "U.S. Department of Commerce, Bureau of Economic
  Analysis, Average Transaction Price per New Car"; Table 10.11 "Bureau of Economic Analysis,
  Underlying Detail, Motor Vehicle Output, 2025 and Ward's Communications". So the car price is BEA's
  (public domain at its origin) and the truck price mixes BEA and Ward's.
- **Latest**: 2024; one edition a year or so.
- **Licence**: none found. The citation page names the authors and says "Oak Ridge National
  Laboratory is managed by UT-Battelle for the US Department of Energy"; a contractor's work is not
  automatically a "work of the United States Government". Section 7, question D. The original BEA
  table was not reachable (S16 note below).

### S16. World Bank Commodity Price Data ("Pink Sheet") (CC BY 4.0, optional)

- **Endpoints**: the landing page `https://www.worldbank.org/en/research/commodity-markets` links
  `https://thedocs.worldbank.org/en/doc/<hash>-0050012026/related/CMO-Historical-Data-Annual.xlsx`
  (0.4 MB) and `...Monthly.xlsx`. The hash changes with each release, so the script reads the landing
  page first and takes the link whose text is "Annual prices".
- **Format**: XLSX. Sheet "Annual Prices (Nominal)": row 7 holds names, row 8 units, column A the
  year from 1960. The file's own cover line read "Updated on September 02, 2026"; latest year 2025.
- **Picking**: match the header text, not a column letter. Relevant headers: `Crude oil, Brent`,
  `Crude oil, WTI`, `Coal, Australian`, `Natural gas, US`, `Natural gas, Europe`, `Liquefied natural
  gas, Japan`, `Coffee, Arabica`, `Coffee, Robusta`, `Soybeans`, `Maize`, `Rice, Thai 5%`,
  `Wheat, US HRW`, `Beef`, `Chicken`, `Sugar, world`, `Aluminum`, `Iron ore, cfr spot`, `Copper`,
  `Lead`, `Tin`, `Nickel`, `Zinc`, `Gold`, `Platinum`, `Silver`. 2025 proof: Brent 69 $/bbl, copper
  9,947 $/mt, gold 3,442 $/troy oz, Arabica coffee 8.47 $/kg.
- **Licence**: the World Bank Data Catalog lists the dataset "Commodity Prices - History and
  Projections" (`0038238`, `https://datacatalog.worldbank.org/search/dataset/0038238`) with
  `license_id` "Creative Commons Attribution 4.0" (read through
  `https://ddh-openapi.worldbank.org/search?qname=dataset&param=%22commodity%20markets%22`). The
  Datasets terms (`https://www.worldbank.org/ext/en/legal/terms-conditions/datasets`) grant CC BY 4.0
  unless a dataset is labelled otherwise, add a binding mediation-then-arbitration clause, ask for
  attribution naming the World Bank, the dataset and the data source, and carve out third-party data
  that may need its provider's consent. The workbook's "Description" sheet names its sources per
  series, among them Bloomberg, S&P Global, the International Coffee Organization and others. The
  site's general terms (`https://www.worldbank.org/ext/en/legal/terms-conditions`) make everything NOT
  covered by such specific terms non-commercial and no-derivatives. Section 7, question A.

### S17. The public-domain statute

17 U.S.C. 105(a), read at `https://www.law.cornell.edu/uscode/text/17/105` on 2026-12-21:
"Copyright protection under this title is not available for any work of the United States
Government, but the United States Government is not precluded from receiving and holding copyrights
transferred to it by assignment, bequest, or otherwise."

## 4. USGS MCS 2026 PDFs: which have a US price row and a world table

All read with `pdftotext -raw` (xpdf 4.00, the one in Git for Windows' mingw64). Header row of the US
block: `2021 2022 2023 2024 2025e`. "World" columns are 2024 and 2025e unless noted.

| Commodity | US price row (label as printed; unit) | 2025e | World table and its total row | US production row |
|---|---|---|---|---|
| iron-steel | none in dollars; only "Producer price index, steel mill products (1982=100)" | 290 | "World Production" pig iron and raw steel, million t: total `1,280 1,300 1,880 1,900` (pig 2024, 2025e; steel 2024, 2025e) | "Raw steel production" 82 |
| iron-steel-scrap | "Price, average, delivered, No. 1 heavy melting composite price, dollars per metric ton" (label spans two lines) | 319 | not used | |
| iron-ore | "Price, average unit value reported by mines, dollars per metric ton" | 89 | Mine production, usable ore then iron content, thousand t (the chapter's unit): `2,600,000 2,600,000 1,600,000 1,600,000`, then reserves in million t | "Iron ore" 38,000 (thousand t) |
| aluminum | "Price, ingot, average U.S. market (spot), cents per pound" | 180 | Smelter production and capacity: `72,800 74,000 78,800 79,700` (thousand t) | "Primary" 660 |
| copper | "Price, annual average, cents per pound:" then three rows: U.S. producer cathode; COMEX; LME grade A | 490; 480; 440 | Mine and refinery production: `23,000 23,000 27,600 29,000` (thousand t) | "Mine, recoverable" 1,000 |
| nickel | "Price, average annual, London Metal Exchange" then "Dollars per metric ton" and "Dollars per pound" | 15,000 $/t | Mine production: `3,710,000 3,900,000` (t) | "Mine" 10,000 |
| zinc | "Price, average, cents per pound:" then North American; LME cash | 149; 130 | Mine production: `11,900 13,000` (thousand t) | "Mine, zinc in concentrates" 670 |
| lead | "Price, average, North American, cents per pound" | 106 | Mine production: `4,600 4,500` (thousand t) | "Mine, lead in concentrates" 280 |
| tin | "Price, average, cents per pound:" then New York dealer; LME cash | 1,600; 1,500 | Mine production: `294,000 290,000` (t) | none (no US mine production; secondary only) |
| gold | "Price, dollars per troy ounce" (Engelhard) | 3,300 | Mine production: `3,280 3,300` (t) | "Mine" 160 |
| silver | "Price, bullion, average, dollars per troy ounce" | 38 | Mine production: `25,300 26,000` (t) | "Mine" 1,100 |
| platinum-group | "Price, dollars per troy ounce:" then Palladium; Platinum; Iridium; Rhodium; Ruthenium | Pd 1,100; Pt 1,200 | Mine production, palladium then platinum: `217,000 190,000 179,000 170,000` (kg) | "Mine production:" Palladium 6,200; Platinum 1,800 (kg) |
| lithium | "Price, annual average-real, battery-grade lithium carbonate, dollars per metric ton" (label spans two lines; values on the next line) | 9,000 | Mine production: `8222,000 8290,000` (t): footnote 8 glued on, and the total leaves out the US | "Production W" (withheld) |
| cobalt | "Price, average, dollars per pound:" then U.S. spot, cathode; LME cash | 21; 15 | Mine production: `302,000 310,000` (t) | "Mine" 300 |
| cement | "Price, average mill unit value, dollars per metric ton" | 160 | Production and capacity: `3,900,000 3,800,000 3,800,000 3,800,000` (thousand t) | "Portland, blended, and masonry cement" 84,000 |
| sand-gravel (construction) | "Price, average unit value, dollars per metric ton" | 14.50 | `World total NA NA` | "Sold or used by producers" 870 (million t) |
| stone-crushed | "Price, average unit value, dollars per metric ton" | 18.50 | `World total NA NA` | "Sold or used by producers" 1,500 (million t) |
| gypsum | "Price, annual average, dollars per metric ton:" then Crude, f.o.b. mine; Calcined, f.o.b. plant | 13; 62 | Mine production: `162,000 160,000` (thousand t) | "Crude" 20,000 |

**Does `-raw` keep rows parseable? Yes, with these traps**, all seen in the 2026 files:

1. **Footnote markers glue onto numbers.** `World total (rounded) 8222,000 8290,000` (lithium: footnote
   8 + 222,000), `Australia 765 730 434 460 7100,000` (copper reserves), `Australia 98,000 45,000
   925,000,000` (nickel reserves: footnote 9 + 25,000,000, which still looks like a valid number),
   `Australia 284 280 1113,000` (gold). A number whose first group has four or more digits before a
   comma is certainly glued; a valid-looking one can be too. Two remedies for the script: read the PDF
   with a library that reports each text item's height (pdf.js does) and drop the small superscript
   items; or keep a per-commodity list of the footnote numbers on that row. Either way, check the
   parsed figure against the narrative sentence most chapters print (iron-steel: "produced 82 million
   tons of raw steel in 2025").
2. **Markers inside values**: `e` before an estimate (`e160`, `e13.90`), `W` withheld, `NA`, `--`
   zero, `(1)` or `(2)` for "less than half a unit", `>` for "more than".
3. **Labels span lines**: lithium's and scrap's price labels take two lines and lithium's values sit
   alone on the third; copper, zinc, tin, cobalt, gypsum and the platinum group put their prices on
   sub-rows under a header line ending in a colon.
4. **Units differ per chapter**: the line `(Data in ... unless otherwise specified)` under each title
   gives the unit (thousand t, t, million t, kg, metric tons of contained metal).
5. **Two tables side by side**: iron-steel prints pig iron and raw steel in one row; aluminum and
   cement print production then capacity; copper prints mine then refinery.

## 5. Alternatives per kind, compared

**Metals and ores (price).** USGS MCS (S1): public domain, a US price per metal, once a year, PDF.
World Bank Pink Sheet (S16): monthly and annual XLSX, world benchmark prices for aluminum, copper,
lead, tin, nickel, zinc, iron ore, gold, platinum and silver, but CC BY 4.0 with extra terms and
third-party inputs; no cobalt, lithium or palladium. FRED republishes some (terms below). LME and
COMEX themselves: not checked (exchange data are licensed products). **Best: MCS; Pink Sheet only if
the finding clears it.**

**Metals and ores (production).** MCS world tables (S1) are the only public-domain world figures
found. worldsteel (raw steel) refuses Claude. **Best: MCS.**

**Energy.** EIA covers US prices, US production and world production in machine-readable form with
no key (S2 to S5). The Pink Sheet adds European and Japanese gas and Australian coal prices. The IEA
and the Energy Institute's Statistical Review sit behind a Cloudflare challenge. **Best: EIA.**

**Staple foods (production).** FAS PSD (S6) is public domain and covers grains, soybeans, sugar,
coffee and the main meat and milk producers. FAOSTAT is the only true world source for milk, eggs and
potatoes, but its API answered 401 "Missing Authorization Header" (needs a key) and its bulk host's
robots.txt answered 403; ERS reprints FAOSTAT's potato table (S11). **Best: PSD; FAOSTAT-derived rows
only after finding B.**

**Staple foods (price).** ERS (S7 to S12) gives US retail prices (milk, eggs, meat, sugar, potatoes)
and farm prices (corn, wheat, rice, soybeans), all public domain at origin; the Pink Sheet gives world
export prices (CC BY). BLS's own average-price series are unreachable (403) and FRED's copies come
with terms that forbid extraction. **Best: ERS.** No retail coffee price was found outside BLS.

**Building materials.** MCS for cement, sand and gravel, crushed stone and gypsum (US price; world
production for cement and gypsum only). Lumber: no readable public-domain source (BLS PPI 403;
research.fs.usda.gov 403; FAOSTAT forestry blocked as above); the Pink Sheet's sawnwood is tropical
hardwood, not softwood. Glass: none found (the MCS covers industrial sand and soda ash, its raw
materials, not glass).

**Vehicles.** US production: EPA Trends (model year, for sale in the US, public domain, final a year
late) or Fed G.17 (calendar year, US assemblies, monthly, built on Ward's counts). US sales: BEA's
series is the standard, but BEA's motor-vehicle tables were not found on www.bea.gov, apps.bea.gov
disallows `/national/`, the BEA API was not tried, and FRED's copy (`TOTALSA`, which names BEA's
Supplemental Estimates, Motor Vehicles release as its source) carries a notice on its page that the
data are copyrighted and that the series notes must be checked before sharing. Average new-vehicle price: TEDB's tables of BEA's average transaction price (S15) are the
only government-sourced figure found; Kelley Blue Book's site refuses Claude by name; Cox
Automotive's site allows reading but no terms of use or licence was found in its page sitemap
(nothing read there is cleared for reuse); Edmunds answers 403. World production and sales: only
OICA, whose legal notice (`https://oica.net/legal-notice/`, read 2026-12-21) reserves all reproduction
rights and says electronic reproduction is "strictly prohibited unless expressly authorized by OICA";
its "Download full data" buttons open a pop-up loaded by script, which this scan did not open.

**FRED as a shortcut for everything (rejected).** fred.stlouisfed.org serves `fredgraph.csv?id=<series>`
with no key and robots allows it, but its legal page (`https://fred.stlouisfed.org/legal/`, read
2026-12-21) tells users not to mine, scrape or extract FRED data, says series with a copyright notice
belong to third parties and need the owner's permission for anything beyond personal use, and its
full terms bar using FRED content to develop or train machine-learning systems. Go to each agency
directly instead.

## 6. Recommendation

### 6.1 The smallest set that covers the list

| # | Source | Covers |
|---|---|---|
| 1 | USGS MCS per-commodity PDFs (S1) | Price (US) and world production: iron ore, raw steel (production only), aluminum, copper, nickel, zinc, lead, tin, gold, silver, platinum, palladium, lithium, cobalt, cement, gypsum; US price and production: construction sand and gravel, crushed stone; scrap steel price |
| 2 | EIA: MER CSV (S2), dnav (S3), IES CSVs (S4) | Crude (WTI, Brent; US and world production), natural gas (Henry Hub, retail; US and world), coal (power-plant cost; US and world), gasoline, diesel, electricity (US price; US and world generation), uranium (US price and production) |
| 3 | USDA FAS PSD all-data or per-group zip (S6) | World (tracked countries) and US production: wheat, corn, rice, soybeans, sugar, coffee, beef, pork, chicken, milk |
| 4 | USDA ERS CSVs (S7 to S12) | US prices: milk, eggs, beef, pork, chicken (retail); corn, wheat, rice, soybeans (farm); sugar (world raw, US raw, retail); potatoes (retail, 2023); US production: eggs, potatoes, meat |
| 5 | EPA Automotive Trends Table 2.1 (S13) | US light-vehicle production (model year) |
| 6 | TEDB Tables 10.10 and 10.11 (S15), after finding D; Fed G.17 (S14) as the calendar-year production check | Average new car and new light-truck price (BEA's); US assemblies |

Optional seventh, after finding A: the World Bank Pink Sheet (S16) for world benchmark prices
(coffee, Brent and Dubai crude, Australian coal, wheat, maize, Thai rice, soybeans, beef, chicken,
world sugar, metals), which would also give coffee a price at all.

### 6.2 What stays uncovered, and why

| Good | Gap | Why |
|---|---|---|
| Eggs | world production | only FAOSTAT has it; its API needs a key and its bulk host's robots.txt answers 403 |
| Milk | a true world total | PSD tracks 18 countries; FAOSTAT as above |
| Potatoes | world production as public domain | ERS's world table is FAOSTAT's (finding B) |
| Coffee | any price under a public-domain licence | BLS's retail series unreachable; the Pink Sheet's ICO prices need finding A |
| Raw steel | a price in dollars | MCS gives an index and a scrap price; worldsteel refuses Claude |
| Lumber (softwood) | price and production | BLS, FAOSTAT forestry and the Forest Service statistics site are unreadable to a script |
| Glass | everything | no source found |
| Sand and gravel, crushed stone | world production | USGS prints "NA" |
| Uranium | world production | not in EIA's IES; world-nuclear.org fills its page by script; the OECD NEA refuses Claude |
| Vehicles | world production and sales | OICA's terms forbid electronic reproduction |
| Vehicles | US sales | BEA's table not reached (robots on apps.bea.gov; API not tried); FRED's copy is marked copyrighted |

## 7. Licence and terms questions that need a dated finding before the numbers ship in `data/` (CC0)

- **A. World Bank Pink Sheet.** CC BY 4.0 per the Data Catalog, plus a mandatory mediation and
  arbitration addition, an attribution format, and a carve-out for third-party data. Can CC BY facts
  sit in a CC0 folder with the attribution kept in each row's `sources`? Are any of its series
  (Bloomberg, S&P Global) third-party data that needs consent?
- **B. FAOSTAT, and ERS's Table09 built from it.** FAO's Statistical Database Terms of Use
  (`https://www.fao.org/contact-us/terms/db-terms-of-use/en/`, read 2026-12-21) license datasets under
  CC BY 4.0 complemented by additional terms that limit use to research, statistical, scientific
  and evidence-based decision-making purposes and bar use in promoting a commercial enterprise, plus a
  third-party carve-out. Does a game's market widget fit those purposes, and does ERS reprinting the
  table change anything (it should not)?
- **C. Third-party figures that US agencies reprint.** USGS's own front matter (S1) reserves
  "copyrighted material contained within this report"; its price rows name S&P Global Platts, the LME,
  COMEX, Engelhard and Benchmark Mineral Intelligence. ERS reprints ICE sugar futures and computes
  potato prices from Circana scanner data. The Fed's assemblies and TEDB's truck price rest on Ward's
  counts. EIA warns that IES data are estimated partly from "third-party commercial sources". Are the
  annual averages these agencies publish free to reuse as published facts, row by row?
- **D. Transportation Energy Data Book.** No licence statement on tedb.ornl.gov; ORNL is run by
  UT-Battelle. Either a finding that its tables may be reused, or the BEA original (average
  transaction price per new car) read from BEA itself.
- **E. USDA reuse statement.** None could be read (www.usda.gov and www.fas.usda.gov answer 403);
  the finding can rest on 17 U.S.C. 105 (S17). Low risk; listed so nobody assumes a statement was
  read.

## 8. Sources a script cannot use (do not retry)

| Host or source | Status on 2026-12-21 |
|---|---|
| www.sciencebase.gov (MCS data release CSVs) | robots refuses ClaudeBot, anthropic-ai, Claude-Web (known 2026-12-21; DOI redirect confirmed) |
| www.usgs.gov | robots.txt answers 403 (CloudFront) |
| api.bls.gov, www.bls.gov, download.bls.gov | disallow all / 403 (known 2026-12-21; not re-read) |
| www.nass.usda.gov | robots disallows all (known 2026-12-21; not re-read) |
| www.usda.gov, www.fas.usda.gov, research.fs.usda.gov | robots.txt answers 403 |
| api.eia.gov (EIA API and its bulk files) | needs a key (`API_KEY_MISSING`) |
| faostatservices.fao.org (FAOSTAT API) | needs a key (401 "Missing Authorization Header") |
| bulks-faostat.fao.org (FAOSTAT bulk zips) | robots.txt answers 403 (S3 AccessDenied); not read |
| fenixservices.fao.org | 521 |
| apps.bea.gov `/national/` | robots disallows; the BEA API under `/api/` was not tried |
| worldsteel.org | robots names ClaudeBot and anthropic-ai: refused |
| www.kbb.com | robots names ClaudeBot, Claude-User, Claude-SearchBot: refused |
| www.oecd-nea.org | robots names Claude agents: refused |
| www.iea.org, www.energyinst.org, data.worldbank.org | Cloudflare challenge on robots.txt (403) |
| www.edmunds.com, www.bts.gov | robots.txt answers 403 |
| mymarketnews.ams.usda.gov | robots.txt timed out after 30 s; not read |
| oica.net | readable, but its legal notice forbids electronic reproduction; downloads behind a script pop-up |
| fred.stlouisfed.org | readable, but its terms forbid extraction; many series marked copyrighted |
| world-nuclear.org | readable, but the uranium production page is filled by script (no table in the HTML) |
| EIA `/international/data/browser/` and `/international/data/world/...` | 404; use the CSVs in S4 |
| EPA summary trends tool (edap.epa.gov Qlik app) | browser export only; use the report PDF or CSVs |
