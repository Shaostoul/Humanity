# Patents near cloud light that is worked out ahead

**Researched 2026-12-24**, about 20:50 to 21:00 PST, by a Claude session, on public web pages. **Not legal advice; the writer is not a lawyer.**
It goes on from [2026-12-23-cloud-rendering-patents.md](2026-12-23-cloud-rendering-patents.md), whose four "do not" lines still hold.

## The question

Our cloud bodies are made ahead by our own simulation, so their light can be made ahead too. For each cell of a body we would keep nine numbers
(spherical harmonics, the smooth shapes a direction's light can be written in) that say how much sunlight, bounced about inside the cloud, reaches it for
**any** direction of the Sun. The game then marches its rays through the body and looks the light up for where the Sun is now. May we?

## The short answer

**Nothing we found stands in the way.** The one patent whose text describes this very thing for a cloud, Microsoft's of 2002, lapsed in 2019. Six more near it have
lapsed or expired. Two live Chinese patents and one pending application each need a step we do not have. This was a search by hand on the web, not a professional one, so
it says "we looked and found nothing", not "there is nothing".

**Do not** (besides the four lines of the day before):

5. keep one set of sky harmonics for each of several clock times and blend the two nearest while the game runs (Tencent, live to 2043, China). Ours are asked by the
   Sun's direction, never by the clock. **This holds for the light of the whole game, not only for clouds;**
6. draw clouds to a picture and then work out shafts of light over that picture in Unity's HDRP (Perfect World, live to 2040, China). We do not use Unity.

## What we found

Every page was opened on 2026-12-24 by a page reader. "Read" says the claim's own words were seen; "summary only" that they were not. The status words are Google's,
which it calls an assumption, not a legal conclusion.

### 1. The closest: Microsoft, 2002, light carried by the object itself

- **US7262770B2**, "Graphics image rendering with radiance self-transfer for low-frequency lighting environments". Priority 2002-03-21, granted 2007-08-28.
  <https://patents.google.com/patent/US7262770B2/en>
- **Status, read:** "PATENT EXPIRED FOR FAILURE TO PAY MAINTENANCE FEES", 2019-09-30, in force from 2019-08-28. Its full term would have ended on 2024-05-26 in any case.
- **Claims, summary only:** light written as harmonics, multiplied by numbers worked out ahead for points on an object's surface.
- **Its description, read:** "FIG. 12 illustrates images of a cloud model for which volumetric self-transfer was used." So the idea of a cloud that carries its own light has been public
  since 2002, and the patent on it is over.

### 2. Its neighbours, all over

- **US7167176B2**, the same numbers squeezed into clusters, Microsoft, priority 2003-08-15: "Expired - Lifetime", 2024-06-03. Claim 1, read, is about the corners of a
  mesh, not a volume. <https://patents.google.com/patent/US7167176B2/en>
- **US7212207B2**, light by ray tracing on a graphics card with stored numbers, Sony, priority 2003-08-20: "Expired - Lifetime", 2024-03-06. Claims, summary only.
  <https://patents.google.com/patent/US7212207B2/en>
- **US7990377B2, US8190403B2, US7940268B2, US8009168B2**, "Real-time rendering of light-scattering media", Microsoft, priority June 2007. All four lapsed for unpaid fees: 2019-09-09,
  2020-07-06, 2019-06-17, 2019-10-07. Claims, summary only: three need smoke made of a sum of round blobs; **the first, by the summary, does not in its main claims**, but works
  its light out while drawing, not ahead.
  <https://patents.google.com/patent/US7990377B2/en>, <https://patents.google.com/patent/US8190403B2/en>, <https://patents.google.com/patent/US7940268B2/en>,
  <https://patents.google.com/patent/US8009168B2/en>

### 3. Live or pending, in China only

- **CN116524063B**, "光照颜色的计算方法、装置、设备及介质" (a way of working out the colour of light), Tencent, filed 2023-07-04, granted 2023-09-22, "Active", 2043-07-04.
  A paper with the same title is listed for Hong Kong (HK40091129A); whether it belongs to this one the page does not say. <https://patents.google.com/patent/CN116524063B/zh>
  - **Claims 1 and 2, read:** several sets of sky harmonics made from pictures of the surroundings, one for each marked hour, put in the game's install package; the game finds the two
    hours nearest its clock, blends the sets, and colours an object by them.
  - **What it means:** ours come from no picture and no hour, and light a volume from inside. Line 5 above keeps it so.
- **CN111968215B**, "一种体积光渲染方法、装置、电子设备及存储介质" (drawing shafts of light), Perfect World, filed 2020-07-29, granted 2024-03-22, "Active", 2040-07-29.
  <https://patents.google.com/patent/CN111968215A/zh>
  - **Claim 1, read:** make Unity's high definition pipeline, draw the cloud to a target, work out the light in the air for each pixel of the screen, draw that with the same pipeline.
- **CN120163918A**, "体积云的处理方法、装置、电子设备以及存储介质" (handling volume clouds), Innopeak Technology, filed 2024-09-27 with a US priority of 2023-12-15 (63/610,871), "Pending".
  <https://patents.google.com/patent/CN120163918A/zh>
  - **Claim 1, read:** an editor's window with one part for making clouds and one for drawing them, each with its own settings.
  - **What it means:** nothing for drawing. **If we ever build a cloud editor, read this again first.** A US application from the same priority may exist; the page lists none.
- **CN104143205A**, clouds with light worked out ahead into a 3D picture, Harbin Dianshi, filed 2013-05-11: "Withdrawn", since 2017-08-08.
  <https://patents.google.com/patent/CN104143205A/zh>

### 4. Searches that found nothing

- Six pictures of light from six sides, the common way for smoke in games ("six-way lighting"): papers, engine manuals and open code, no patent.
- Cloud patents of NVIDIA, Epic, Activision, Asobo, Tencent (beyond the one above), NetEase or miHoYo since 2020: none came up.

### 5. Older published work

- Sloan, Kautz and Snyder, 2002, the paper behind the first patent: <https://jankautz.com/publications/prtSIG02.pdf>
- Harris and Lastra, 2001, clouds with their light worked out ahead: <https://www.cs.unc.edu/techreports/01-005.pdf>

Both came up in the search. Neither was read through for this note.

## What is still unknown, and what would settle it

- **The exact words of the claims marked "summary only".** They are on the pages above. All of those patents are over, so little hangs on it.
- **Whether a lapsed US patent could be brought back.** Not looked into. The first one's full term is over since May 2024, so for it the question is moot.
- **Whether a patent exists that a web search does not show.** As in the note before this one: only a professional search settles it.

## What it means for this project

**Certain:** every US patent found on light stored ahead has lapsed or expired; the three live or pending papers are listed for China only.

**A judgement call:** going ahead, with lines 5 and 6 written into the clouds' and the light's design documents. If a person or company writes to us about any of this, stop, and
have a lawyer read it.

Again: this is not legal advice.
