# May the map packs carry NOAA's fine coastal survey, and is it the right one?

**Researched 2026-12-27.** Not legal advice, and we are not lawyers.

## The question

ETOPO 2022 has a cell of 460 m. Straits narrower than that, like the Port Washington Narrows beside Bremerton, read as land in
it, and the game drew them 1 to 2 m deep. May we use NOAA's Continuously Updated Digital Elevation Model (CUDEM) for the sea
floor of our map packs, and does it have the depths?

## The short answer

**Yes in the United States, where it has no copyright, and it has the depths.** We credit it as it asks to be cited. NOAA does
not say what holds abroad; see "What is still unknown".

## Findings

### 1. The licence

- Source: NCEI's metadata record for the 1/9 arc-second tiles,
  https://www.ncei.noaa.gov/metadata/geoportal/rest/metadata/item/gov.noaa.ngdc.mgg.dem:199919/html, read 2026-12-27.
- Its words: "Produced by the NOAA National Centers for Environmental Information. Not subject to copyright protection within
  the United States."
- Under other constraints it asks to be cited: Cooperative Institute for Research in Environmental Sciences (CIRES) at the
  University of Colorado, Boulder, 2014, DOI 10.25921/ds9v-ky35, with the subset used and the date.
- "Not to be used for navigation." The game's sea is no chart, and nothing in the app offers it as one.

### 2. What it is

- Same source: land and sea floor in one, a sample every 1/9 arc-second (about 3 m) near the coast, in squares of a quarter
  degree. Horizontal datum NAD83 (EPSG 4269), heights above NAVD88 (EPSG 5703).
- Puget Sound is 22 files, 4.2 GB, each 180 to 204 MB:
  https://chs.coast.noaa.gov/htdata/raster2/elevation/NCEI_ninth_Topobathy_2014_8483/wash_pugetsound/index.html.
  `ncei19_n47x75_w122x75_2023v1.tif` (204 MB) holds Silverdale, Dyes Inlet, the Narrows and Bremerton.

### 3. Its zero is not mean sea level

- Source: NOAA's station Seattle, 9447130, epoch 1983-2001,
  https://api.tidesandcurrents.noaa.gov/mdapi/prod/webapi/stations/9447130/datums.json?units=metric: mean sea level 4.443 m and
  NAVD88 3.134 m on the station's own scale. So mean sea level stands 1.31 m above the survey's zero there, and a depth is
  1.31 m more than the survey's number. `survey_sea_level_m` in `data/maps/levels.ron` holds it.

### 4. The depths it has

Read point by point from NOAA's map service (https://gis.ngdc.noaa.gov/arcgis/rest/services/DEM_mosaics/DEM_tiles_mosaic/ImageServer)
on 2026-12-27, as metres under mean sea level, beside ETOPO's reading (a plus is land):

| Where | Survey | ETOPO |
|---|---|---|
| off Silverdale, 47.645, -122.690 | 3.4 | 1.9 |
| 47.640, -122.692 | 10.5 | 10.2 |
| Dyes Inlet, 47.625, -122.690 | 23.0 | 12.9 |
| the inlet's mouth, 47.607, -122.675 | 21.2 | 17.2 |
| the Narrows, 47.5832, -122.648 | 14.1 | +6.0 |
| the Narrows, 47.5810, -122.642 | 8.0 | 1.9 |
| the Narrows, 47.5800, -122.636 | 9.8 | +1.7 |
| the Narrows, 47.5793, -122.630 | 9.4 | +8.7 |
| the Narrows, 47.5750, -122.624 | 9.2 | 0.4 |
| Sinclair Inlet, 47.551, -122.640 | 15.6 | 12.1 |

### 5. The alternatives

- **USGS's topobathymetric model of Puget Sound** (1 m, https://usgs.gov/data/topobathymetric-model-puget-sound-washington-1887-2017):
  finer than a lattice of 27 m can hold, and Puget Sound only. CUDEM covers the other coasts of the country in the same form.
- **NOAA's older 1/3 arc-second model of Puget Sound** (2014): the same sound at 10 m, from older surveys, one region a file.
- **ETOPO 2022** stays for the rest of the world.

## What this means for us

- The builder takes the squares it finds in a folder (`--survey`, `crates/humanity-terrain/src/map_build/survey.rs`). Elsewhere
  the sea floor is ETOPO's.
- A pack that holds any of it names it in its manifest (`SURVEY_NOTICE`); `data/credits.ron` has its row.

## What is still unknown

1. **Outside the United States.** The record speaks of the United States only. NOAA gives ETOPO 2022 away under CC0 worldwide and
   names CUDEM among its sources, which speaks for the same will, but it is not a statement about this dataset. A person could
   ask NCEI in one line.
2. **The other coasts' zero.** Mean sea level stands otherwise above NAVD88 on each coast. The number here is Seattle's; a pack on
   another coast needs its own.
