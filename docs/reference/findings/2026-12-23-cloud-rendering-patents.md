# Patents near the clouds we plan to draw

**Researched 2026-12-23**, about 20:00 to 22:10 PST, by a Claude session, on public web pages. **Not legal advice; the writer is not a
lawyer.**

## The question

May we build the next clouds (shapes from our own simulation of moist air, kept as blocks of density with a distance beside it, a
moving block round the eye, finer noise near the eye, light kept in the same block) without using a method somebody holds a patent on?

## The short answer

**Nothing we found stands in the way, as long as we keep to the four "do not" lines below.** One application comes close, in China only,
and one step of it is easy to leave out. The search was by hand on the web, not a professional search of the registers, so this says "we looked
and found nothing", not "there is nothing". Guerrilla Games, whose published talks describe clouds of this kind, says nothing about patents or
reuse on the pages we could read. We use none of its code, pictures or data.

**Do not:**

1. put made-up samples between two real ones along a ray, their value filled in from the two (Wuming Technology's application);
2. step off a found surface by less than one voxel along its normal and take the colour there (Philips);
3. draw a volume as a stack of flat pictures stamped side by side on tiled textures (Intuitive Research and Technology);
4. squeeze the distances into the spare bits of another volume (Siemens). Ours have a channel of their own.

## What we found

Every page below was opened on 2026-12-23. "Read" says whether the claim's own words were seen, or only a page reader's summary of them.

### 1. The closest: an application in China, still pending

- **CN118154755A**, "体积云的渲染方法、装置、计算机设备及存储介质" (a way of rendering volume clouds), Wuming Technology (Hangzhou). Filed 2024-03-15, published
  2024-06-07, examination asked for 2024-06-25, shown as "Pending", no filing in any other country listed.
  <https://patents.google.com/patent/CN118154755A/zh>
- **Claim 1, read:** "在所述第一采样点和所述第二采样点之间进行插值，得到第三采样点" (our translation: "interpolate between the first and the second sampling point to get
  a third"), and that third point is called "虚拟采样点", a virtual one. The density of all three comes from a 3D map, and the cloud is drawn from
  all of them.
- **What it means:** the made-up point is the heart of the claim. A march that takes only real samples, however long its steps, has none. Its claims 4
  to 7 add a finer map near the view and a coarser one farther off, made from an octree; they depend on claim 1.

### 2. Philips: a medical picture of a surface inside a volume

- **US12211137B2**, "Displaying a three dimensional volume", Koninklijke Philips N.V. Priority 2019-10-14, granted 2025-01-28, "Active", "2040-10-06
  Anticipated expiration"; also in Europe, Japan and China. <https://patents.google.com/patent/US12211137B2/en>
- **Claim 1, summary only:** for each pixel, step along the line of sight to a point that meets a threshold, go on by less than a voxel along the surface's normal, and
  take the pixel's value there. The wanted surface may be one of density, temperature or colour (claim 13).
- **What it means:** we add density up along the ray and take no colour from one point behind a skin.

### 3. Intuitive Research and Technology: stacks of flat pictures

- **US12033268B2**, "Volumetric dynamic depth delineation". Priority 2021-08-03, "Active, expires 2042-12-30".
  <https://patents.google.com/patent/US12033268B2/en>
- **Claim 1, read:** it begins "A method for displaying sequential two-dimensional data referenced to a three-dimensional representation". The pictures become textures, are
  stamped onto tiled ones, and a second march lights them.
- **What it means:** ours is a true 3D texture made from a simulation. There is no row of pictures at any step.

### 4. Siemens: distances hidden in spare bits

- **US10339699B2**, "Adaptive usage of available storage for accelerated volume rendering", Siemens Healthineers AG. Priority 2017-06-07, "Active",
  "Anticipated expiration 2037-06-07". <https://patents.google.com/patent/US10339699B2/en>
- **Claim 1, summary only:** make a distance field of the empty space, choose a way to compress it, and merge it into another set of data that says which part each voxel
  belongs to.
- **What it means:** keeping distances is older than this and is not what it claims; hiding them in the other data's unused bits is.

### 5. Lapsed, or not about this

- **US8190403B2** and **US8009168B2**, "Real-time rendering of light-scattering media", Microsoft, priority 2007-06-26. Both show "PATENT EXPIRED FOR FAILURE TO PAY
  MAINTENANCE FEES" (2020-07-06 and 2019-10-07). Smoke as a sum of round blobs.
  <https://patents.google.com/patent/US8190403B2/en>, <https://patents.google.com/patent/US8009168B2/en>
- **US7245301B2**, fog between the faces of an object, Microsoft, priority 2000-11-21: "Expired - Lifetime".
  <https://patents.google.com/patent/US7245301B2/en>
- **US12122420B2**, "Computer vision system", Movidius (Intel), "Active, expires 2041-04-17": a sparse tree of voxels for robots and headsets. **Its claims were
  not read.** We plan no tree. <https://patents.google.com/patent/US12122420B2/en>

### 6. What the published talks say

- Guerrilla's page for the 2023 talk, by Andrew Schneider, dated 05 August 2023, names compressed distance fields, shapes from fluid simulation, finer detail added to
  dense voxels, and quicker sampling of light. It has no sentence on patents, licences or reuse; the foot of the page speaks of Sony's trade marks only.
  <https://www.guerrilla-games.com/read/nubis-cubed>. The same holds for its pages of 2017 and 2022
  (<https://www.guerrilla-games.com/read/nubis-authoring-real-time-volumetric-cloudscapes-with-the-decima-engine>,
  <https://www.guerrilla-games.com/read/nubis-evolved>).
- A web search for patents of Sony Interactive Entertainment or Guerrilla on clouds found none.

### 7. Older published work

- Nested grids centred on the viewer: Losasso and Hoppe, 2004: "caches the terrain in a set of nested regular grids centered about the viewer."
  <https://hhoppe.com/proj/geomclipmap/>
- Fine detail added to a coarse simulation afterwards: Kim, Thürey, James and Gross, 2008: "allowing high-resolution detail to be added as a post-processing step."
  <https://www.cs.cornell.edu/~tedkim/wturb/>

## What is still unknown, and what would settle it

- **Whether a patent exists that a web search does not show.** A search of the registers by class (G06T 15/08, volume rendering; G06T 15/06, ray tracing) and by owner
  would narrow it. Only a patent lawyer's search settles it, for a fee.
- **The exact words of Philips' and Siemens' first claims**, which we have only as summaries. Their PDFs hold them; reading those is free.
- **The state of the Chinese application**, from China's own register. Check again before a release that would be sold or shown there as a product.
- **Whether the 2023 slides themselves name a patent.** We read the talk's own page, not the slides.

## Sources we could not reach

- The slides, <https://advances.realtimerendering.com/s2023/Nubis%20Cubed%20(Advances%202023).pdf>: over 10 MB, more than our reader takes.
- <https://www.freepatentsonline.com/12211137.html> and <https://www.freepatentsonline.com/12033268.html>: 403, for the claims' words.
- Hart 1996 on stepping by a distance function (<https://link.springer.com/article/10.1007/s003710050084>) and Cohen and Sheffer 1994 on empty space
  (<https://link.springer.com/article/10.1007/BF01900696>): behind a sign-in. Zuiderveld and others 1992 on the same (<https://doi.org/10.1117/12.131088>): an empty page.
  Harris and others 2003 on simulated clouds (<https://dl.acm.org/doi/10.5555/844174.844189>): 403. All four would show how old these steps are.

## What it means for this project

**Certain:** the Microsoft patents above have lapsed; the four live documents each require a step that our plan does not have; the pages we read give no licence and
name no patent.

**A judgement call:** going ahead with the plan as it stands, with the four "do not" lines written into the clouds' design document, so that nobody adds one of those steps
later as a harmless speed-up. If a person or company writes to us about any of this, stop, and have a lawyer read it.

Again: this is not legal advice.
