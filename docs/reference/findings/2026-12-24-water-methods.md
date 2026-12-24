# Which published water methods may we use?

**Researched 2026-12-24**, about 01:25 to 01:50 PST, by a Claude session, on public web pages. Every page below was read on that date.
**We are not lawyers, and this is not legal advice.**

## The question

Which published ways of simulating and drawing water may an open-source game (our own Rust and WGSL, written from the papers) use without
stepping on a patent in force or on somebody's code licence?

## The short answer

**The plain, older methods are open. Several of the best-known newer ones are not, in the United States.** Four of them matter most:

1. **Position based dynamics and position based fluids: leave out.** NVIDIA holds the basic method until 2027-08-14 and a parallel
   particle solver until 2033-12-31.
2. **MLS-MPM and APIC as published: leave out.** Disney holds the particle-to-grid step that both use until 2037-09-01. The open WebGPU
   water demos use that step. Their MIT licence cannot give away Disney's patent.
3. **A splash played back as a sequence of changing meshes, started by a game event: leave out.** Warner Bros. holds this until 2041-02-05.
   Playing back particles, a height field or a volume instead is a different thing.
4. **Water surface wavelets (2018) and narrow band FLIP (2016): leave out**, until 2039-07-20 and 2034-01-30.

**Open to us:** PIC/FLIP, shallow water by Kurganov and Petrova, virtual pipes, wave particles, Zhu and Bridson surfaces, marching cubes,
surface nets, dual contouring. **Open with one step done differently:** screen-space fluid drawing, whose NVIDIA patent runs until
2032-09-15.

**Do not:**

1. add up the drops' thickness on screen as a sum of half-spheres (NVIDIA), or throw away inner drops by their distance to the surface
   before measuring thickness (Samsung);
2. carry spin or a velocity matrix from particles to the grid and back (Disney);
3. move particles to a guessed place and then correct that place with constraints (NVIDIA);
4. drag a level set along beside FLIP particles and set the particles out afresh from it (Dongguk University);
5. start a splash when a cell's depth changes by more than a set amount in one step, or lay ripples finer than the grid over a simulated
   height field (NVIDIA);
6. couple a floating body by spreading the change in its displaced volume to the cells around it (NVIDIA);
7. play a pre-computed splash as a run of differently built meshes, or squeeze such meshes to four bytes a position (Warner Bros.);
8. simulate a finer 3D window inside a coarser 3D simulation of the same fluid (Pixar).

## How this was read

- **Patents.** Each patent page was opened on Google Patents, and the words of its independent claims were read, not a summary. Google says of
  its status line: "The legal status is an assumption and is not a legal conclusion." The fee and lapse events shown there come with the
  page. The US patent office's own file was not opened.
- **Our working rule:** a claim covers a method only when every step of the claim is there. A step done in an equivalent way may still count.
  Only a lawyer can judge that.
- **Free software is not exempt.** 35 USC 271(a) speaks of "whoever without authority makes, uses, offers to sell, or sells".
  <https://www.law.cornell.edu/uscode/text/35/271>. Running a solver at home and shipping only its result is still using it.
- **Term:** a US patent ends "20 years from the date on which the application" was filed, plus any adjustment.
  <https://www.law.cornell.edu/uscode/text/35/154>. An owner's own paper counts against a patent only if it came out more than a year before
  filing. <https://www.law.cornell.edu/uscode/text/35/102>. Ordinary applications are published after 18 months, unless the applicant asks
  otherwise. <https://www.law.cornell.edu/uscode/text/35/122>
- **Fees** fall due 3.5, 7.5 and 11.5 years after grant, with six months' grace. <https://www.law.cornell.edu/uscode/text/35/41>
- **Where.** Unless a line says otherwise, the page lists a US patent only, with no sister patent in another country.
- **Code licences** were read from each repository's own licence file. An MIT or BSD text gives the author's permission only, never that of
  somebody else who holds a patent. Whether each licence fits with ours was not examined, because the plan is our own code.

---

## 1. Position based dynamics and position based fluids

**Published:** Müller, Heidelberger, Hennix and Ratcliff, "Position Based Dynamics", VRIPHYS 2006
(<https://matthias-research.github.io/pages/publications/posBasedDyn.pdf>: it "immediately works on the positions"). Macklin and Müller,
"Position Based Fluids", SIGGRAPH 2013 (<https://history.siggraph.org/?p=108378>).

- **US7616204B2, in force, "Method of simulating dynamic objects using position based dynamics", NVIDIA.** Filed 2006-03-07, granted
  2009-11-10, last fee paid 2021, ends **2027-08-14**. Claim 1 in our words: hold a position and a speed for a point, guess its next
  position, correct the guess with several constraints, then take the new speed from the old and the corrected position. Quote: "updating the
  estimated next position based on a plurality of constraints". This is the whole basic method. <https://patents.google.com/patent/US7616204B2/en>
- **US9589383B2, in force, "Unified position based solver for visual effects", NVIDIA.** Filed 2013-12-31, granted 2017-03-07, fees paid 2020
  and 2024, ends **2033-12-31**. Claim 1: particles with constraints, guess speeds and positions from an outside force, find neighbours,
  solve the constraints again and again with all particles in parallel, then set new speeds and positions. Quote: "solving a plurality of
  constraints iteratively related to said visual effect". **Position based fluids on a graphics card does each of these steps.**
  <https://patents.google.com/patent/US9589383B2/en>
- **US11270041B2, in force, "Position-based dynamics simulation", NVIDIA** (the later kind known as XPBD). Filed 2018-09-24, granted
  2022-03-08, fee paid 2025, ends **2040-04-06**. Claim 1 keeps a running total of each constraint's force and adds a small part each pass.
  <https://patents.google.com/patent/US11270041B2/en>
- **US20150161810A1, dead: the application on position based fluids itself, NVIDIA.** Filed 2013-12-10. "ABANDONED -- FAILURE TO RESPOND TO AN
  OFFICE ACTION" (2016-10-28). It frees nothing, because the two patents above still stand. <https://patents.google.com/patent/US20150161810A1/en>
- US9613449B2 (NVIDIA, ends 2033-12-31) is about stacks of objects with scaled masses, not water.
  <https://patents.google.com/patent/US9613449B2/en>
- **In China only:** CN115906703A, Northeastern University, filed 2022-12-05, shown as granted, claims position based fluid on a graphics card
  with a screen-space surface. <https://patents.google.com/patent/CN115906703A/en>

**Code:** PositionBasedDynamics (Bender and others), MIT.
<https://github.com/InteractiveComputerGraphics/PositionBasedDynamics/blob/master/LICENSE>. NVIDIA's FleX is under an "Nvidia Source Code
License (1-Way Commercial)", not an open licence. <https://github.com/NVIDIAGameWorks/FleX/blob/master/LICENSE.txt>. NVIDIA's PhysX is under
BSD 3-Clause (<https://github.com/NVIDIA-Omniverse/PhysX/blob/main/LICENSE.md>) and its Warp under Apache 2.0
(<https://github.com/NVIDIA/warp/blob/main/LICENSE.md>). Apache 2.0 does carry a patent permission, but only for claims "necessarily infringed
by" the contributor's own code (<https://www.apache.org/licenses/LICENSE-2.0>), so it would not cover a solver we write ourselves.

**Verdict: no** in the United States until 2033-12-31.

## 2. Drawing particle water in screen space

**Published:** van der Laan, Green and Sainz (NVIDIA), "Screen Space Fluid Rendering with Curvature Flow", I3D 2009
(<https://wstahw.win.tue.nl/edu/2IV05/andrei/particle_rendering/provided/p91-van_der_laan.pdf>: "The method is not based on polygonization").
Truong and Yuksel, "A Narrow-Range Filter for Screen-Space Fluid Rendering", 2018 (<https://ttnghia.github.io/posts/narrow-range-filter>:
smoothing by "considering the depth values in a narrow range").

- **US8947430B1, in force, "System and method for rendering a particle-based fluid surface", NVIDIA** (the 2009 paper's three authors). Filed
  2010-02-26, granted 2015-02-03, all fees paid (the last 2026-07-23), ends **2032-09-15**. Every independent claim needs **all** of: a depth
  picture in which "each particle is rendered as a screen-oriented quad"; smoothing it, by any filter; a position and a normal for each
  pixel from the smoothed depth; shading from those; **and** a thickness that is the sum, over the particles, of one written formula:
  the square root of (1 - x² - y²), a half-sphere. <https://patents.google.com/patent/US8947430B1/en>
  **What it means:** the smoothing filter does not matter; the thickness formula does. A thickness measured in another way leaves a required
  step out. The narrow-range filter alone changes nothing here.
- **US10002432B2, in force, "Method and apparatus for rendering target fluid", Samsung.** Filed 2016-08-25, granted 2018-06-19, ends
  2036-12-16. Claim 1: know each drop's distance to the surface, "discarding internal particles of the target fluid" by it, take thickness
  from depth, draw. A sister application in Korea is not active. <https://patents.google.com/patent/US10002432B2/en>
- **US10290142B2, in force, "Water surface rendering in virtual environment", Wargaming.** Filed 2018-05-17, ends 2037-06-23. Claim 1, for
  any water surface: use a shadow map for the shadow on the surface **and** for a shadow "at a plurality of depths within a body of fluid",
  change the surface effects by the one and the underwater effects by the other. <https://patents.google.com/patent/US10290142B2/en>
- **US10002456B2, in force, same title and owner.** Ends 2037-06-23. Claim 1: draw a displaced water mesh, then sharpen where each view ray
  meets it with one named step (height difference divided by its slope, scaled). Halving the interval is not that step.
  <https://patents.google.com/patent/US10002456B2/en>
- **US10272337B2, in force, Capcom**, ends 2037-07-14: a flat 2D fluid simulation run on a card that turns to face the camera.
  <https://patents.google.com/patent/US10272337B2/en>
- **Lapsed:** US8368688B2, "Method for rendering fluid", Institute for Information Industry, fees unpaid 2021-03-15.
  <https://patents.google.com/patent/US8368688B2/en>. **Withdrawn or ended in China:** CN103679802A and CN106408639A. **Granted, China only:**
  CN117830495A (2024, several fluids drawn in screen space).
- **None found:** a patent on the narrow-range filter, or one of Autodesk's on smoothing particle depth. Searched: "narrow-range filter",
  "Truong", "Yuksel", "University of Utah", "Autodesk", with "screen space", "fluid", "depth", "thickness".

**Code:** the authors' own <https://github.com/ttnghia/RealTimeFluidRendering> has no licence file, and its header template ends "All rights
reserved": read the paper, not the code. "Splash" has a narrow-range filter under MIT, but it also uses the half-sphere thickness (see 3).

**Verdict: yes with care.** Use our own thickness, keep all drops, and leave Wargaming's two-part shadow out.

## 3. Particles and a grid together

### MLS-MPM and APIC

**Published:** Jiang, Schroeder, Selle, Teran and Stomakhin, "The Affine Particle-In-Cell Method", SIGGRAPH 2015
(<https://disneyanimation.com/publications/the-affine-particle-in-cell-method/>). Hu and others, "A Moving Least Squares Material Point
Method", SIGGRAPH 2018 (<https://github.com/yuanming-hu/taichi_mpm>).

- **US10503845B2, in force, "Particle-in-cell methods preserving shearing and rotation", Disney** (inventors include two of the APIC paper's
  authors). Filed 2015-12-28, granted 2019-12-10, first fee paid 2023-05-23, ends **2037-09-01**. Claim 1, for any material: "transferring
  system information including angular momentum information from particles to a grid", then back with velocities, so that angular momentum is
  kept, then draw the result. **This is APIC, water included.** <https://patents.google.com/patent/US10503845B2/en>
- **None found** on the "moving least squares" part of MLS-MPM. Searched: "moving least squares", "MLS-MPM", "Taichi", "Hu", "Jiang",
  "University of Pennsylvania". The method as published still moves velocities with APIC's matrix, so Disney's claim reaches it.
- **US10210287B2, in force, "Augmented material point method for simulating phase changes and varied materials", Disney.** Filed 2014-07-03,
  fees paid 2022 and 2026-07-24, ends 2035-08-22. Needs a material "undergoing a phase transition between two states", so melting or
  freezing done with MPM and a pressure step. <https://patents.google.com/patent/US10210287B2/en>
- **US10019827B2, lapsed: the snow patent, Disney.** "PATENT EXPIRED FOR FAILURE TO PAY MAINTENANCE FEES", in effect 2026-07-10.
  <https://patents.google.com/patent/US10019827B2/en>
- US10733336B2 (Disney, ends 2037-01-06) is for solids on a grid of changing fineness. US11966999B2 (Tencent, ends 2042-09-24) is for MPM
  "on multiple Graphics Processing Units (GPUs)", so more than one card. US20200302672A1 (University of California, "polynomial
  particle-in-cell") was abandoned in 2021. <https://patents.google.com/patent/US10733336B2/en>,
  <https://patents.google.com/patent/US11966999B2/en>, <https://patents.google.com/patent/US20200302672A1/en>

**The open demos, their code read:** WebGPU-Ocean and Splash by matsuoka-601 are both MIT, "Copyright (c) 2025 matsuoka-601"
(<https://github.com/matsuoka-601/WebGPU-Ocean/blob/main/LICENSE>, <https://github.com/matsuoka-601/Splash/blob/main/LICENSE>). In both, the file
`mls-mpm/p2g_1.wgsl` adds `C * distance` to each particle's velocity, which is the APIC step, and `render/thicknessMap.wgsl` draws each
particle as a quad with `sqrt(1.0 - r2)` and adds them up, which is NVIDIA's formula. **They touch both patents. Do not copy them.** Electronic
Arts' WebGPU demo of position based MPM (BSD 3-Clause) has a matrix step of the same kind in `shaders/g2p2g.wgsl`.
<https://github.com/electronicarts/pbmpm/blob/main/LICENSE.md>. The MLS-MPM authors' code is MIT.

**Verdict: no** in the United States, as published. MPM with FLIP's plain velocities might be free of claim 1; ask a lawyer first.

### PIC and FLIP

**Published:** Brackbill and Ruppel, "FLIP", Journal of Computational Physics, August 1986 (<https://www.osti.gov/scitech/biblio/5496383>).
Zhu and Bridson, "Animating Sand as a Fluid", SIGGRAPH 2005 (<https://www.cs.ubc.ca/~rbridson/docs/zhu-siggraph05-sandfluid.pdf>: "Our core
representation is a cloud of particles").

- **None found in force on the basic method.** Searched: "FLIP", "fluid implicit particle", "PIC", "pressure projection", "Bridson", "Autodesk",
  "Naiad", "Bifrost", "Weta", "Pixar", "DreamWorks". Age helps: a patent by the 2005 authors on what their paper shows had to be filed by
  about August 2006, so its 20 years would be over, bar an adjustment of days.
- **Expired:** US6266071B1, Stam's stable fluid solver, ended 2018-11-20. <https://patents.google.com/patent/US6266071B1/en>
- **Extras to leave out:**
  - US11373353B1, Tencent, ends 2041-02-26, also filed in China. FLIP with an added correction to the particle's **position**, scaled by a
    "trap-breaking parameter". Plain FLIP moves particles with the grid's velocity only. <https://patents.google.com/patent/US11373353B1/en>
  - US9367956B2, Pixar, ends 2034-10-25: a fine window of cells simulated inside a coarse one. US8725476B1 (ends 2031-04-23) and US8970592B1
    (ends 2033-03-27), Lucasfilm: a second, finer pass on a grid shaped like the camera's view. <https://patents.google.com/patent/US9367956B2/en>,
    <https://patents.google.com/patent/US8725476B1/en>, <https://patents.google.com/patent/US8970592B1/en>
  - US10055875B2 (ends 2034-09-08), US9087411B2 (ends 2033-07-26) and US10489521B2 (ends 2034-01-15), NVIDIA: tall cells, a multigrid that keeps
    and then drops air bubbles on columns, and a density step with weights made to add up to one.
    <https://patents.google.com/patent/US10055875B2/en>, <https://patents.google.com/patent/US9087411B2/en>,
    <https://patents.google.com/patent/US10489521B2/en>
  - US7565276B2, Seoul National University, ends 2027-01-28: "derivative particles" on an octree. <https://patents.google.com/patent/US7565276B2/en>

**Code:** fluid-engine-dev (Doyub Kim), MIT. <https://github.com/doyubkim/fluid-engine-dev/blob/main/LICENSE.md>

**Verdict: yes.**

### Narrow band FLIP

**Published:** Ferstl, Ando, Wojtan, Westermann and Thuerey, Eurographics 2016
(<https://www.cs.cit.tum.de/en/cg/research/publications/2016/narrow-band-flip-for-liquid-simulations/>: it "only uses FLIP particles within a
narrow band of the liquid surface"). The page names no patent.

- **US9111056B2, in force, "Method and apparatus of fluid simulation", Dongguk University (Korea).** Filed 2014-01-30, granted 2015-08-18, fees
  paid 2019 and 2023, ends **2034-01-30**. Claim 1: start a level set, a velocity field and FLIP particles; move the level set and the field;
  rebuild both; "redeploying the FLIP particles for the simulation object"; make the field incompressible; update the particles. The
  description keeps particles in zones by depth. Older than the paper by two years, and close to it.
  <https://patents.google.com/patent/US9111056B2/en>. Korean sister KR101514806B1: shown "Active", ends 2034-01-20, last fee shown 2019.
  <https://patents.google.com/patent/KR101514806B1/en>

**Verdict: no** in the United States and Korea until 2034. Plain FLIP keeps particles all through the water, moves only them, and has no level
set to carry.

## 4. Height-field water

### Shallow water with dry cells

**Published:** Kurganov and Petrova, "A Second-Order Well-Balanced Positivity Preserving Central-Upwind Scheme for the Saint-Venant System",
Communications in Mathematical Sciences 5(1), March 2007 (<https://projecteuclid.org/euclid.cms/1175797625>, seen only through a search
result). Chentanez and Müller (NVIDIA), "Real-time Simulation of Large Bodies of Water with Small Scale Details", SCA 2010
(<https://matthias-research.github.io/pages/publications/hfFluid.pdf>: "supports wet-dry regions tracking"). Mei, Decaudin and Hu, "Fast Hydraulic
Erosion Simulation and Visualization on GPU", 2007 (<https://hgpu.org/?p=2256>).

- **None found** on Kurganov and Petrova's scheme or on virtual pipes. Searched: "shallow water", "Saint-Venant", "wet dry", "flux", "virtual
  pipes", "erosion", "height field", with NVIDIA, Epic, Ubisoft, Tencent and Sony.
- **US8878856B1, in force, "depicting a body of water utilizing a height field and particles", NVIDIA** (the 2010 paper's two authors). Filed
  2010-06-29, granted 2014-11-04, all fees paid (the last 2026-04-22), ends **2032-04-15**. It does not claim the solver or the dry cells. It
  claims two extras. Claim 1: find breaking-wave cells by comparing each cell's change of depth in one step with a set value, make particles
  there, and change the height field for them. **Claim 23, very wide:** a height field of waves whose drawing is improved by "adding waves
  having wave lengths smaller than a resolution of a grid". <https://patents.google.com/patent/US8878856B1/en>
- **US8041550B1, in force, two-way coupling of rigid bodies, NVIDIA.** Filed 2008-07-25, all fees paid, ends **2030-01-25**. Claim 1: "projecting
  a rigid body onto a two-dimensional simulation plane", work out how much more each covered cell is displaced than before, spread that to
  the cells around, set new heights. <https://patents.google.com/patent/US8041550B1/en>
- **US8204725B1, in force, breaking waves, NVIDIA.** Ends 2030-08-23. Finds overturning waves and builds a sheet of water from two lines along
  the crest. <https://patents.google.com/patent/US8204725B1/en>
- **US7921003B2, in force, Adobe.** Ends 2029-07-06. Water columns that stand square to a surface, at least one of them "in a direction other
  than that of a gravity field". In our ring, columns must follow the local pull. <https://patents.google.com/patent/US7921003B2/en>
- **US10685152B2, in force, Take-Two.** Ends 2028-10-06. Thin sweat or blood running over a 3D body, worked out on its unrolled skin. Relevant
  to wet skin and walls, not a pool. <https://patents.google.com/patent/US10685152B2/en>
- **Expired:** Nintendo's layered water surface, US7539606B2, ended 2024-08-23. <https://patents.google.com/patent/US7539606B2/en>

**Verdict: yes** for the solvers and for virtual pipes. **With care** for the extras of the 2010 paper.

### What the pool in the game uses (added 2026-12-24, 03:20 PST)

- **The flow:** Stelling and Duinmeijer, "A staggered conservative scheme for every Froude number in rapidly varied shallow water flows",
  International Journal for Numerical Methods in Fluids 43(12), 2003 (<https://doi.org/10.1002/fld.537>, seen through search results). A
  journal paper of civil engineers, 23 years old: a patent on what it shows had to be filed by about 2004. **None found.**
- **The ripples:** Tessendorf, "Interactive Water Surfaces", 2004
  (<https://jtessen.people.clemson.edu/reports/papers_files/Interactive_Water_Surfaces.pdf>): the pull on each place of the surface is a sum over its
  neighbours with weights worked out beforehand. **None found.** Searched: "Tessendorf", "Rhythm and Hues", "iWave", "convolution", "vertical derivative", with
  "patent" and "height field". A patent by the author had to be filed by about 2005 and would be over.
- **Care taken:** both run on the **same** cells, so nothing finer than the simulated grid is laid over it (NVIDIA's claim 23), no splash is
  started by a cell's change of depth (claim 1), and there is no store of wave profiles (US11010509B2).

**Verdict: yes.**

### Jeschke and Wojtan 2023

"Generalizing Shallow Water Simulations with Dispersive Surface Waves", NVIDIA and ISTA, ACM Transactions on Graphics 42(4), August 2023.
Neither author page names a patent, a licence or any code (<https://research.nvidia.com/labs/prl/shallow-water-simulation>,
<https://visualcomputing.ist.ac.at/publications/2023/GSWSDSW/>; the second lists four corrections to the paper, needed when writing from it).

- **None found.** Searched: "Jeschke", "Wojtan", "Institute of Science and Technology Austria", "dispersive", "bulk flow", "Airy", 2023 to
  2025. By the rules above, a US application by the authors had to be filed by about August 2024 and would normally be public by about
  February 2026. An applicant can ask for no publication, and NVIDIA patented the same author's 2018 method, so this is "looked and not
  found", not "clear".

**Verdict: yes with care.** Look again before building on it.

### Wave particles (2007) and water surface wavelets (2018)

- **Wave particles**, Yuksel, House and Keyser, SIGGRAPH 2007 (<https://www.cemyuksel.com/research/waveparticles/>: "based on the new concept
  of wave particles"). **None found.** Searched: "wave particles", "Yuksel", "House", "Keyser", "Texas A&M". No code or licence on the page.
  **Verdict: yes.** Laid over a coarser simulated height field they would meet NVIDIA's claim 23 above, so use them alone.
- **Water surface wavelets**, Jeschke and others, SIGGRAPH 2018 (<https://visualcomputing.ist.ac.at/publications/2018/WSW/>).
  **US11010509B2, in force, NVIDIA.** Filed 2018-08-21, granted 2021-05-18, fee paid 2024-10-23, ends **2039-07-20**. Claim 1: wave strengths on
  a grid, moved, spread or reflected by a pixel shader; "precomputing wave profiles and storing the wave profiles in a wave profile
  buffer"; heights from that buffer. A second application was abandoned in 2024. <https://patents.google.com/patent/US11010509B2/en>. A
  co-author's simplified code is MIT, "Copyright (c) 2018 Tomas Skrivan"
  (<https://github.com/lecopivo/WaterSurfaceWavelets/blob/master/LICENSE>), which does not settle NVIDIA's patent. Tencent has a pending
  application on the same kind of buffer, US20250308123A1. <https://patents.google.com/patent/US20250308123A1/en>. **Verdict: no.**

## 5. Playing a pre-computed splash back

**Is the idea claimed by anyone? Yes, by Warner Bros., and closely.**

- **US12033282B2, in force, "Heterogenous geometry caching for real-time rendering of images of fluids", Warner Bros. Entertainment.** Priority
  2019-07-26, granted 2024-07-09, ends **2041-02-05**. <https://patents.google.com/patent/US12033282B2/en>
  - **Claim 1:** in real time, an "interrupt signal from a game triggering insertion of a heterogeneous mesh sequence"; fetch the meshes one
    after another by a number for each frame; put each into the scene; draw. Where the meshes are kept, in a texture or a buffer, does not
    matter.
  - **Claim 16, for the preparing side:** make such a sequence with a physics engine at 12 bytes or more a position, then squeeze the positions
    to **four bytes or less**, and store it for real-time drawing.
  - The text gives no definition of "heterogenous". It names a "homogenous mesh sequence" as something else. Our reading: heterogenous means
    that the mesh is built differently from frame to frame, as cut-out water always is.
- **US12400403B2, in force, same owner.** Ends 2040-07-27. As above, but the sequence is chosen "via a neural network".
  <https://patents.google.com/patent/US12400403B2/en>
- **US20250356592A1, pending, same owner.** Filed 2025-08-05. As published it is about making and squeezing such a sequence after a game event. Its
  final words are not known yet. <https://patents.google.com/patent/US20250356592A1/en>
- **It was public earlier.** On 2017-02-23 a SideFX employee wrote on SideFX's forum that one kind of vertex animation texture "only works for
  meshes that keep the same topology", and to use the FLUID kind for changing ones, in Unreal Engine 4.
  <https://www.sidefx.com/forum/post/218333/>. That is 29 months before Warner's first date, and it is not among the older works listed on the
  patent's page. A lawyer could use it to attack the patent. Until one does, the patent stands.
- **None found** on playing back stored **particles**, height fields or volumes after a game event. Searched: "precomputed", "pre-simulated",
  "particle cache", "playback", "splash", "geometry cache", "mesh sequence".
- Not about us: EP3659117B1 (Baobab Studios, offsets between two character rigs), CN102542596A (Microsoft, baked characters with a control
  chain), EP2419883B1 (texture films on page-description objects).

**SideFX Labs' licence** (we would use none of it): its LICENSE.md, "Copyright (c) 2026 Side Effects Software Inc.", allows use and change in source and
binary form if the notice is kept and the company's name is not used to promote the result. It says nothing on patents.
<https://github.com/sideeffects/SideFXLabs/blob/Development/LICENSE.md>

**Verdict: no** for a sequence of differently built meshes. **Yes** for stored particles, height fields or volumes. **With care** for one mesh that
keeps the same points in every frame, with positions kept larger than four bytes.

## 6. Building a surface from particles

- **Zhu and Bridson 2005** (source above). None found in force; too old for its own patent. **Yes.** A Japanese patent on smoothing such a surface with
  particle averages, JP5342761B2 (Prometech), lapsed 2023-08-16. <https://patents.google.com/patent/JP5342761B2/en>
- **Yu and Turk**, "Reconstructing Surfaces of Particle-Based Fluids Using Anisotropic Kernels", SCA 2010, longer version 2013
  (<https://faculty.cc.gatech.edu/~turk/my_papers/sph_surfaces.pdf>: "a sum of anisotropic smoothing kernels"). No patent of the authors found.
  But **US8199148B2, in force, "System and method for surfacing of particle systems", Digital Domain** (filed 2008-08-01, all fees paid, ends
  **2031-04-13**) claims: simulate with particles of fixed shape; afterwards "replacing particles within the particle system with dynamic
  shapes"; work out each shape from its neighbours' places and density; spread them into one surface. The description names ellipsoids.
  <https://patents.google.com/patent/US8199148B2/en>. **With care: leave it out until 2031.** A Korean one, KR20130078102A, lapsed in 2018.
- **Marching cubes.** US4710876A, General Electric, Cline and Lorensen, filed 1985-06-05: "Expired - Lifetime", ended 2005-06-05.
  <https://patents.google.com/patent/US4710876A/en>. **Yes.**
- **Surface nets.** Gibson, MERL TR99-24, April 1999 (<https://www.merl.com/publications/TR99-24>). There **was** a patent, US6084593A, Mitsubishi
  Electric, filed 1998-05-14: it ended 2018-05-14. The European application was withdrawn. <https://patents.google.com/patent/US6084593A/en>.
  **Yes.**
- **Dual contouring.** Ju, Losasso, Schaefer and Warren, SIGGRAPH 2002 (<https://history.siggraph.org/?p=118419>). **None found** on the basic method.
  Searched: "dual contouring", "hermite data", the four names, "Rice University". Later patents build on it for other uses. **Yes.**

**Code, all in Rust:** splashsurf, MIT (<https://github.com/InteractiveComputerGraphics/splashsurf/blob/main/LICENSE>); fast-surface-nets-rs, MIT as GitHub
reports it (<https://github.com/bonsairobo/fast-surface-nets-rs>, licence file not read); salva, a particle fluid, Apache 2.0
(<https://github.com/dimforge/salva/blob/master/LICENSE>, which methods it uses was not checked).

---

## What is still unknown, and what would settle it

- **Whether a patent exists that a web search does not show.** Google Patents closes its own search to programs, so we searched through a general search
  engine and followed the "similar" and "cited by" lists. A search of the registers by class and owner would narrow it. A patent lawyer's
  search settles it, for a fee.
- **How wide the claims reach in court:** NVIDIA's claim 23, Disney's "angular momentum information", Warner's "heterogenous". A lawyer's opinion, for
  a fee.
- **Fresh US applications.** Two of ByteDance's are shown as allowed or granted, and their final claims were not seen: US20240282037A1 (particles that
  imitate an object's motion; as published, extremely wide; allowed 2026-10-27) and US20240087202A1 (recolouring a displayed fluid). Free to
  read once out. <https://patents.google.com/patent/US20240282037A1/en>, <https://patents.google.com/patent/US20240087202A1/en>
- **Other countries.** Nearly all of the above is US only. China has several narrow ones of its own, listed where they came up; they were not searched
  for one by one.

**When to look again** (a patent lapses if a fee is missed, dates worked out from the grant dates):

| Date | What |
|---|---|
| 2027-08-14 | The basic position based dynamics patent ends (the 2013 one stays) |
| 2027-08-18 | Dongguk's FLIP patent lapses if its last fee is not paid |
| 2027-12-10 | Disney's APIC patent lapses if its second fee is not paid |
| 2028-07-09 | Warner's mesh sequence patent lapses if its first fee is not paid |
| before we build it | Jeschke and Wojtan 2023, and Warner's pending application |

## Sources we could not reach

- Lists of patents by inventor (Jeschke, Müller-Fischer, Chentanez, Macklin) on <https://patents.justia.com/inventor/stefan-jeschke> and its sister pages:
  403. They would have shown any later NVIDIA water application at a glance.
- Kurganov and Petrova's abstract at <https://projecteuclid.org/euclid.cms/1175797625>: an empty page; and at the journal's own site: 403.
- Mei and others at <https://inria.hal.science/inria-00402079>: a bot check. We used hgpu.org.
- Brackbill and Ruppel at <https://www.sciencedirect.com/science/article/pii/0021999186902111>: 403. We used the US government's OSTI record.
- Dual contouring's PDF at <https://www.cs.wustl.edu/~taoju/research/dualContour.pdf>: a connection error. We used SIGGRAPH's own page.

## What it means for this project

**Certain, as shown on the pages above:** the NVIDIA, Disney, Dongguk, Digital Domain and Warner Bros. patents named as in force are shown as active, with
fees paid where due; the marching cubes, surface nets, stable fluids and snow patents are over; the two WebGPU demos contain both the matrix
step and the half-sphere thickness.

**A judgement call:** our reading of each claim, and every verdict in this table.

| Method | Free to use | Why |
|---|---|---|
| Position based dynamics, position based fluids | **No** (US) | NVIDIA: US7616204B2 to 2027, US9589383B2 to 2033, US11270041B2 to 2040 |
| Screen-space drawing, curvature flow or narrow-range filter | **Yes, with care** | NVIDIA US8947430B1 to 2032 needs the half-sphere thickness; use another |
| APIC, and MLS-MPM as published | **No** (US) | Disney US10503845B2 to 2037 |
| MPM snow | Yes, with care | Its own patent lapsed in 2026; use no APIC and no melting (Disney, to 2035) |
| PIC/FLIP | **Yes** | From 1986 and 2005; none found in force on the basic method |
| Narrow band FLIP | **No** (US, Korea) | Dongguk US9111056B2 to 2034 |
| Shallow water, Kurganov and Petrova | **Yes** | None found |
| Chentanez and Müller 2010 | Yes, with care | The solver is not claimed; its splash trigger and fine ripples are, to 2032 |
| Virtual pipes, Mei 2007 | **Yes** | None found |
| Jeschke and Wojtan 2023 | Yes, with care | None found, but the same author's 2018 method was patented |
| Stelling and Duinmeijer 2003; Tessendorf's ripples 2004 | **Yes** | None found; both older than a patent lasts from its year of filing |
| Wave particles 2007 | **Yes** | None found; not on top of a coarser simulated height field |
| Water surface wavelets 2018 | **No** (US) | NVIDIA US11010509B2 to 2039 |
| Splash as a run of differently built meshes | **No** (US) | Warner Bros. US12033282B2 to 2041 |
| Splash as stored particles, heights or a volume | **Yes** | None found; no mesh sequence |
| Zhu and Bridson surface | **Yes** | None found in force |
| Anisotropic kernels, Yu and Turk | Yes, with care | Digital Domain US8199148B2 to 2031 |
| Marching cubes, surface nets, dual contouring | **Yes** | Expired 2005, expired 2018, none found |

### What we therefore use (a recommendation)

**(a) For the offline solver of our own:** plain PIC/FLIP from Zhu and Bridson on one even grid, with particles all through the water, only plain
velocities passed between particles and grid, no level set carried along and no finer window inside; its results are stored as particles, a
height field or a volume, never as a run of changing meshes, and where one still mesh is needed it is made with Zhu and Bridson's surface and marching
cubes or surface nets. **(b) For drawing water with one screen-space pass:** our own shader from the two papers, with the narrow-range filter for
depth, and a thickness read from the water's density on the solver's grid or from the gap between the front and the back of the water, never
the sum of half-spheres; the same pass draws stored splashes and live water. **(c) For a live flood on the graphics card:** the same PIC/FLIP in
compute shaders, one card, no velocity matrix, no position constraints, and nothing copied from the WebGPU demos. **(d) For a live pool
surface:** Kurganov and Petrova's shallow water on a grid fine enough to hold the smallest ripple we show, with columns along the local pull,
swimmers and boats acting through pressure under them and not through displaced volume spread to the cells around, and splashes started by
how fast a body hits the water, not by a cell's change of depth. Virtual pipes are the simpler mode. Jeschke and Wojtan's waves can come later,
after a second look for a patent.

**What was built of (b) and (c), 2026-12-24** (`docs/design/water-effects.md`, section 6): the flood is that PIC/FLIP. Its surface is found by a ray
through the grid of how full the cells are, its thickness is added up along that ray through the same grid, and no bit of water is left out
of it by how deep it lies: every one is in the grid. Loose bits add their own volume over the picture they cover, falling off as one minus the
distance squared, not as the square root of that.

**Water that keeps its volume, read 2026-12-24.** A cell that is crowded or thinned out gets a small term in the pressure equation, so that its
water spreads or closes up again. The idea is Kim, Liu, Llamas, Jiao and Rossignac, "Simulation of Bubbles in Foam with the Volume Control
Method", SIGGRAPH 2007 (<https://yingjie.math.gatech.edu/publications/VolumeControl.pdf>), whose term counts how a whole bubble's volume
has changed; ours counts how full a cell is. **No patent on it was found** in one search of the patent sites (words: divergence, density, particle count,
volume loss, FLIP). The two nearest are particle methods without a pressure grid, so their steps are not ours: CN109063375A, Sun Yat-sen
University, China only, in force until 2038-09-07 (<https://patents.google.com/patent/CN109063375A/zh>), and JP4798661B2, University of Tokyo and
Mizuho, Japan only, shown as expired (<https://patents.google.com/patent/JP4798661B2/en>).

### Beyond this question, seen on the way

- **The sea we already have.** With the wave spectrum on, it adds long trains and two spectrum layers together. DreamWorks' US8232999B2 (ends
  2031-05-26) claims a wave model split into **three** layers of rising frequency and added up. <https://patents.google.com/patent/US8232999B2/en>.
  Somebody should compare the two, and also claim 23 of US8878856B1, before a finer third layer is built. Not judged here.
- **Clouds.** Pixar's US9367956B2 speaks of any fluid, so a cloud simulation with a finer window inside a coarse one belongs under it too.
