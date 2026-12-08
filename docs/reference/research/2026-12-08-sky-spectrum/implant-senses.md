# Augmented senses: what a body-sized implant can see, hear and sense, and what physics forbids

**Researched 2026-12-08** (Pacific time). Every source below was read on that date; each carries its
own date and a link in [Sources](#sources), cited here as [S1], [S2] and so on. Anything not taken
from a source is marked **computed** (arithmetic on sourced numbers, the working shown or easy to
redo) or **estimate** (a judgement). This is a reading of public science for a game premise and a
real-life teaching tool. It is not medical or engineering advice, and nobody who wrote it is a
physician or an instrument builder.

**Why.** The operator, 2026-12-08, quoted exactly:

> Let's go full visible and invisible spectrum. We'll say that humans are evolved and aided by embedded implants making us as capable as possible in our tiny bodies. Y'know just incase we're going somewhere we've never gone and our normal human bodies are too weak to survive because we couldn't see/hear/sense something that we could while augmented. Obviously we want to be as realistic as we can. For things impossible with technology we can use magic. We're trying to avoid as much not theoretically sound technology for the time being.

The first use is the night sky in every band, radio to gamma. The premise covers survival senses in
general, so sections 6 and 7 go beyond the sky.

**Labels used throughout.**

- Evidence: **People** (shown in human beings), **Animals** (shown in animals only), **Theory**
  (worked out on paper, never built).
- Physics: **Sound** (real or near engineering), **Far** (theoretically sound, far future),
  **Forbidden** (physics rules it out at body size: the candidates for "magic" in his words).

**How this was read.** robots.txt was read before fetching from each host. Pages opened directly:
NIST (no robots.txt), NASA NSSDC (`/planetary` allowed), Caltech IPAC, the ING (Isaac Newton Group)
star-count page, FLIR's Lepton page, NASA HEASARC, arXiv abstract pages (crawl delay kept), and
Advances in Radio Science (no robots.txt). Many papers were checked through search-engine abstracts
rather than full text; their entries in [Sources](#sources) say "(abstract)" when that is all that
was read. **Not used:** europepmc.org (its robots.txt disallows ClaudeBot by name); science.org
(refuses automated reading); PubMed and PubMed Central pages (they answered with a browser check,
so nothing was read there); skyandtelescope.org (answered 403). **One slip, owned:** a single
abstract (Palczewska 2014) was fetched from NCBI's E-utilities in the same command that read its
robots.txt, which says `Disallow: /` for everyone; that host was not used again. Nothing was
downloaded, built or run beyond one small arithmetic script (in the session scratchpad, not the
repo).

---

## In short (plain words)

- **Sharpness is set by size, not by cleverness.** Any sensor's finest detail is about
  1.22 x wavelength / width (radians). An eye-sized sensor is sharp from ultraviolet to near
  infrared, fair in heat (thermal) infrared, blurry in far infrared and millimetre waves, and has
  **no sense of direction at all** for most radio. No implant can beat this: it is the wave nature
  of light. X-rays and gamma rays cannot be bent by a lens, so their pictures come from masks and
  grazing mirrors, tens of arcminutes on a head.
- **Where you stand decides what reaches you.** On Earth's ground: visible light, near-infrared
  windows, one heat window (8 to 13 micrometres), radio from about 10 MHz to about 30 GHz, and
  millimetre windows only at high dry sites. No ultraviolet shorter than about 290 nm (all
  ultraviolet C and most ultraviolet B is absorbed [S4]), no X-rays, no gamma rays. **On Mars** (about 1.7% of Earth's air column, no ozone layer, no global magnetic
  field): add ultraviolet down to about 200 nm, a dim share of hard X-rays and gamma rays (about 7%
  at 100 keV, about a third at 1 MeV, straight overhead, computed), and radio down to about 3 MHz by
  day. **In space:** everything.
- **What a lone augmented person could really sense in the sky:** many more stars (about magnitude
  9 to 12 instead of 6, computed), near-infrared that sees partly through dust, the heat glow of
  planets and the Moon, ultraviolet from hot stars, the Sun and the Milky Way as blurry blobs in
  radio, the 2.7 K glow of the Big Bang and which way we are moving through it, and in space the
  brightest X-ray stars and every flare on the Sun's near side. **What they could not:** a sharp radio or microwave
  picture, or faint far-infrared sky, from their own body.
- **Two sound ways past the body's size.** (1) The implant shows data from linked instruments (the
  ship's or a satellite's telescopes), the way a phone shows a weather map. (2) Crew whose implants
  combine into one virtual dish (interferometry): about **720 m** of spread gives naked-eye
  sharpness at the 21 cm hydrogen wavelength, about **3.6 m** at 1 mm (computed). Real radio
  astronomy already does this with fields of simple dipoles (LOFAR [S18]).
- **Real augmentation today:** retinal and cortical implants that give rough sight to blind people,
  near-infrared contact lenses that let people see infrared LED light (2025), more than a million
  cochlear implants, implanted pressure, glucose and radiation sensors. Seeing near infrared through
  injected particles is shown in mice. Adding a colour by gene therapy is shown in monkeys.
- **Survival senses worth building first:** ionizing radiation dose with a solar-flare alarm,
  invisible gases (carbon monoxide, low oxygen, too much carbon dioxide, hydrogen sulphide),
  pressure and leaks (leaks hiss in ultrasound), ultraviolet dose, heat strain, and the body's own
  alarms (blood oxygen, carbon monoxide in the blood, core temperature). Every one has a real sensor
  today; most fit in or on a body.
- **Forbidden at body size (the magic candidates):** a sharp radio picture from one person; zoom
  beyond what the lens width allows; seeing through a wall with nothing shining through it; seeing
  a far star as it is now rather than as it was; sensing neutrinos, gravitational waves or dark
  matter with a body; seeing something that gives off and reflects nothing.
- **It touches open questions** (section 10): the setting says body mods are lost at respawn, so an
  implant that keeps you alive is gone in a new body; "evolved" traits that live in the genes would
  survive respawn under the same rule, genetic modifications are listed as lost, and the setting
  has to say which "evolved" means; and the physics-forbidden senses are exactly where his open
  magic options (M1 to M4) would apply. None of this is decided here.

---

## 1. The rule of sharpness: diffraction

Light is a wave. A sensor of width D cannot resolve detail finer than about **1.22 x lambda / D**
radians, where lambda is the wavelength (the Rayleigh criterion, standard optics). One arcminute
(1/60 of a degree) is 0.00029 radians. The full Moon is about 31 arcminutes wide.

**The naked eye.** 20/20 vision is defined as resolving 1 arcminute; the best measured foveal limit
is about 94 pixels per degree, about 0.64 arcminute [S28]. A 7 mm night pupil would allow about
0.33 arcminute at 550 nm (computed, table below), so the eye's limit is its cone spacing and its
optics, not diffraction. That gap is room for an "evolved" eye to be up to about three times
sharper (section 8).

**Finest detail by band and sensor width (computed, 1.22 lambda / D).** "None" means the sensor is
narrower than the wave, so it has no useful sense of direction at all (a small antenna's pattern is
a broad doughnut covering most of the sky). Values where the width is only a few wavelengths are
rough.

| Band, wavelength | Pupil, 7 mm | Eyeball, 25 mm | Head, 0.2 m | Person-sized dish or array, 1.8 m |
|---|---|---|---|---|
| Radio, 10 m (30 MHz) | none | none | none | none |
| Radio, 1 m (300 MHz) | none | none | none | about 40 degrees (rough) |
| Radio, 21 cm (1.42 GHz, hydrogen) | none | none | none | about 8 degrees (rough) |
| Microwave, 1 cm (30 GHz) | none | 28 degrees (rough) | 3.5 degrees | 23 arcmin |
| Millimetre, 1.06 mm (Big Bang glow peak) | 11 degrees | 3 degrees | 22 arcmin | 2.5 arcmin |
| Far infrared, 100 micrometres | 60 arcmin | 17 arcmin | 2.1 arcmin | 14 arcsec |
| Thermal infrared, 10 micrometres | 6 arcmin | 1.7 arcmin | 13 arcsec | 1.4 arcsec |
| Near infrared, 2.2 micrometres | 1.3 arcmin | 22 arcsec | 2.8 arcsec | 0.3 arcsec |
| Near infrared, 1.0 micrometre | 36 arcsec | 10 arcsec | 1.3 arcsec | 0.14 arcsec |
| Visible, 550 nm | 20 arcsec | 5.5 arcsec | 0.7 arcsec | 0.08 arcsec |
| Ultraviolet, 300 nm | 11 arcsec | 3 arcsec | 0.4 arcsec | 0.04 arcsec |
| Far ultraviolet, 121.6 nm | 4.4 arcsec | 1.2 arcsec | 0.15 arcsec | 0.02 arcsec |
| X-ray and gamma | diffraction is no limit; there is no lens (section 3.6) | | | |

Two more limits sit on top of diffraction. **The air:** turbulence blurs starlight to about an
arcsecond at good sites (standard astronomy), far finer than any eye-sized sensor, so it never
matters at body scale. **The pixels:** a real sensor also needs enough pixels to use its
sharpness (section 3.3 has an example where pixels, not diffraction, set the limit).

---

## 2. The other half: faintness

Sharpness says how fine; collecting area and efficiency say how faint.

- **The eye is a fine but inefficient detector.** At the threshold of seeing, 54 to 148 photons
  must reach the cornea, of which at most 5 to 14 are absorbed by rods [S25]: about a tenth of the
  light does the work. Rods respond to single photons [S25]. The eye adds up light for only a
  fraction of a second (a common textbook figure; an estimate here).
- **What a good implant detector gains (computed).** A detector catching 90% of photons instead of
  about 10%, adding up light for 10 seconds instead of about 0.15, gains about **3.5 magnitudes**
  when the sky's own glow limits it (signal to noise grows as the square root of photons). Widening
  the opening from a 7 mm pupil to 25 mm adds about **1.4 to 2.8 magnitudes** (the low figure when
  sky glow limits, the high figure when it does not). From the naked-eye limit of about magnitude 6,
  that is roughly **magnitude 9 to 12** (computed, rough).
- **What that means in stars (computed).** Integrating Allen's counts of stars per square degree
  by galactic latitude [S26] over the whole sky gives about 3,200 stars brighter than magnitude 6,
  70,000 brighter than 9, 190,000 brighter than 10, 510,000 brighter than 11 and 1.4 million brighter
  than 12. Treat these as rough: catalogue counts of naked-eye stars run higher (a 2014 Sky &
  Telescope article, quoted in search results but refusing our reader, gives 9,096 stars to
  magnitude 6.5). The ratio is what matters: **each magnitude fainter is about 2.7 times as many
  stars.**
- **A tie-in.** The 119,000 HYG stars the game's skybox already draws (docs/design/universe-scale.md)
  are built mostly from Hipparcos, which is complete only to about magnitude 7.3 near the Milky Way
  and 9 at the galactic poles [S27]. So that catalogue is roughly what an augmented eye at the low
  end of this range would see; the high end needs a deeper catalogue.

---

## 3. Band by band

Each band: what is in the sky; the detector physics; whether it fits in or on a body; how sharp;
power and heat; ground versus space; verdict.

### 3.1 Radio (about 10 m down to 1 cm; 30 MHz to 30 GHz)

**In the sky.** The Sun (quiet-Sun flux at 10.7 cm runs from below 50 to above 300 solar flux units
over a cycle [S14]; one unit is 10,000 jansky, so 500,000 to 3 million jansky); its radio bursts;
Jupiter's decametric bursts at about 10 to 40 MHz, which hobbyists receive with simple dipoles
around 20 MHz [S21]; the Milky Way itself, whose radio glow is brighter than a simple receiver's own
noise at low frequencies (the reason LOFAR's field of plain dipoles works [S18]); and the 21 cm line
of hydrogen gas across the galaxy.

**Detector physics.** An antenna. A short antenna catches the same effective area, about
3 x lambda^2 / (8 pi), however short it is, but only over a narrow band: the Chu limit says a lossless
antenna inside a sphere of radius a has a quality factor Q of at least 1/(ka)^3 + 1/(ka), with
k = 2 pi / lambda, and the usable bandwidth is about 1/Q [S19]. Worked (computed):

| Antenna size | At 20 MHz | At 1.42 GHz |
|---|---|---|
| 1 cm (an implant) | about 1.5 Hz of bandwidth: useless | about 34 MHz: workable |
| 1 m (a suit or body length) | about 1.2 MHz: workable | no limit |

**In the body?** Badly. Tissue is salty water and soaks up radio: measured links from inside the
body to its surface lose about 30 dB near 100 MHz and about 65 dB near 900 MHz [S20] (a thousand
to three million times weaker). A body at 310 K also adds its own thermal radio noise. **So radio
antennas belong on the skin or in the suit, not deep inside** (computed and estimate).

**How sharp.** From the table in section 1: no direction at all for one implant; a person-length
array gets about 8 degrees at 21 cm (16 Moon widths) and about 40 degrees at 1 m. The radio sky to
one person is a few big blurs: "the Sun is over there", "the Milky Way is brighter toward
Sagittarius", "Jupiter just burst".

**How faint (computed).** A short antenna at 10.7 cm has an effective area of about 0.0014 m^2.
The quiet Sun at 50 solar flux units then raises its signal by about 0.25 K. A receiver as warm as
a body (310 K) with 100 MHz of bandwidth has about 0.03 K of noise in one second (the radiometer
equation), so **the Sun stands out within about a second**. The brightest radio stars beyond the
Sun (Cassiopeia A, Cygnus A, roughly 1,000 to 2,000 jansky at 1.4 GHz, textbook values not read
for this note) are a few hundred times fainter than the quiet Sun and take minutes to hours to hear
with one antenna. **Estimate:** the Milky Way's hydrogen line is strong enough (on the order of
10 K averaged over a dipole's broad pattern) to be heard in about a minute in a narrow channel, and
its Doppler shifts show the galaxy turning, but with no sense of where in the sky each part is.

**Power and heat.** Receivers are cheap: a radio chip draws milliwatts (estimate, phone-class).

**Ground versus space.** Earth: the ionosphere reflects everything below its plasma frequency,
about 3 to 10 MHz depending on the hour, so ground radio astronomy below about 10 MHz is ruled out,
and 10 to 30 MHz is troubled [S5]. Above about 30 GHz water vapour and oxygen absorb, with the
60 GHz oxygen band opaque (standard atmospheric physics; not read for this note). Mars: its
daytime ionosphere peaks at about 1 to 2.3 x 10^5 electrons per cubic centimetre, a plasma
frequency of about 2.8 to 4.3 MHz [S5b], so radio down to about 3 MHz reaches the ground by day and
lower at night. Space: everything, down to the solar wind's own plasma frequency of about 20 kHz
near Earth's orbit (computed from a typical 5 particles per cubic centimetre).

**Verdict.** A radio "direction and loudness" sense: **Sound.** A sharp radio picture from one
body: **Forbidden.** Crew interferometry (section 4): **Sound** for bright sources.

### 3.2 Microwave and millimetre (1 cm to about 0.3 mm; 30 GHz to about 1 THz)

**In the sky.** The cosmic microwave background, the cooled glow of the early universe, at
2.72548 K [S17], brightest near 1.06 mm (Wien's law, computed). It is the same in every direction
to about 1 part in 100,000, except for a **dipole of 3.36 mK** caused by our own motion: the Sun
moves at **369.82 km/s** relative to it [S17]. Also molecular lines from cold gas clouds.

**Detector physics.** Horns, small dishes and patch arrays feeding radiometers. Room-temperature
receivers are noisy; the best are cooled (estimate, standard practice).

**In or on a body?** On the suit or helmet. Tissue absorption grows with frequency until it is
"highly superficial" [S20b], so millimetre waves stop near the skin (estimate).

**How sharp.** An eyeball-sized horn: about 3 degrees at 1 mm; a head-sized one: about 22
arcminutes; a person-sized dish: 2.5 arcminutes (section 1).

**How faint (computed).** An uncooled receiver at about 300 K with 10 GHz of bandwidth has about
3 mK of noise in one second, so the CMB dipole is, on paper, sensed in seconds to minutes (real
radiometers fight slow drifts; this ignores them). **An augmented person in space could feel which
way they are moving through the universe.** On a planet the warm ground and air drown it.

**Ground versus space.** Earth: only windows at high, dry sites (the ALMA telescope's bands span
35 to 950 GHz on the Chajnantor plateau, about 5,000 m up, the highest bands usable about half the
time [S6]); at humid sea level, poor above about 100 GHz (estimate). Mars: carbon dioxide has no strong
millimetre lines and the air holds little water, so the millimetre sky is probably open (estimate).
Space: open.

**Verdict.** A blurry millimetre sense with the Big Bang's glow and our motion through it:
**Sound** (space). Sharp millimetre pictures: crew arrays a few metres apart (section 4), **Sound**.

### 3.3 Infrared (0.75 micrometres to about 0.3 mm)

Three different physics.

**Near infrared, 0.75 to 2.5 micrometres.**
- *Sky:* cool red stars brighten; dust lanes thin (near infrared passes through dust far better
  than visible light, standard astronomy); the night air itself glows in near infrared lines on
  Earth (estimate).
- *Detectors:* silicon to about 1.1 micrometres; indium gallium arsenide to about 1.7, at room
  temperature (standard). Biology: people see pulsed infrared lasers beyond 900 nm faintly, as
  light of about half the wavelength, through two photons absorbed at once [S32] (**People**, lasers
  only). Upconversion nanoparticles bound to photoreceptors let mice see 980 nm patterns for about
  10 weeks [S33] (**Animals**). Upconversion contact lenses let people detect and locate near
  infrared from LED sources, including a three-colour version, but not yet faint natural light
  [S34] (**People**, 2025). The PRIMA retinal implant is driven by 880 nm light projected from
  glasses [S35] (**People**).
- *Limit inside the eye:* the eye's fluids are water, which absorbs strongly beyond about 1.4
  micrometres (water's absorption bands, standard physics; the eye's media were measured by
  Boettner and Wolter [S51]). So a sensor at the retina is limited to roughly 1.3 micrometres; longer
  near infrared needs a sensor at the surface (estimate).
- *Sharpness:* about 0.6 arcmin at 1 micrometre and 1.3 arcmin at 2.2 micrometres through a 7 mm
  opening: as sharp as the naked eye in visible light.
- *Ground versus space:* Earth's windows: J (1.1 to 1.4), H (1.5 to 1.8), K (2.0 to 2.4)
  micrometres, all clear [S3]. Mars and space: open, apart from carbon dioxide bands on Mars
  (estimate).
- *Verdict:* **Sound**, much of it **People** today.

**Thermal infrared, 3 to 14 micrometres.**
- *Sky:* the Moon and planets glow in their own heat; cool giant stars; warm dust. Most stars are
  faint here.
- *The body problem:* a body at 310 K glows brightest at 9.3 micrometres (Wien, computed), right
  in this band. A heat sensor buried in warm tissue would be blinded by its own surroundings. It
  must sit at the surface behind an infrared window (germanium or chalcogenide glass, standard),
  thermally isolated. Nature's version is the pit viper's pit, a thin membrane heated by radiation
  and read by TRPA1, the most heat-sensitive vertebrate ion channel found so far [S49]
  (**Animals**, natural).
- *Detectors:* uncooled microbolometers. A real example: FLIR's Lepton 3.5, 160 x 120 pixels at
  12 micrometres, thermal sensitivity under 50 mK, **150 mW** typical, 10.5 x 12.7 x 7.2 mm [S22].
  It fits in an eye socket; it is pixel-limited, not diffraction-limited: 57 degrees over 160 pixels
  is about 21 arcmin per pixel (computed).
- *Sharpness:* diffraction allows 6 arcmin through 7 mm and 1.7 arcmin through 25 mm.
- *Faint sky:* needs a detector colder than the scene; space telescopes cool theirs to a few
  kelvin. Not in a body (cryocoolers draw watts, estimate).
- *Ground versus space:* Earth: one useful window, N band (8 to 9 and 10 to 12 micrometres "fair"),
  and the sky is "very high" in brightness there because the air glows [S3]; L band (3.5 to 4
  micrometres) is clear [S3]. Mars: largely open outside carbon dioxide's 4.3 and 15 micrometre
  bands (estimate). Space: open, but your own suit glows.
- *Verdict:* a superb **survival and terrain sense** (people, animals, fires, hot machinery, frost,
  leaks of warm air): **Sound**, near engineering. A faint thermal-infrared sky from an uncooled
  body: an engineering wall, not a law of physics (a cooled suit sensor would do it), so **Far**.

**Far infrared, 15 micrometres to about 0.3 mm.**
- *Sky:* cold dust where stars are born, the glow of galaxies.
- *Detectors:* bolometers cooled to below a few kelvin (standard practice). Not body-scale.
- *Sharpness:* 17 arcmin at 100 micrometres through 25 mm: blurry.
- *Ground:* opaque from Earth's ground except narrow windows at high dry sites (the 330 to 370
  micrometre window is "very low" transparency [S3]). Space: open.
- *Verdict:* **linked-instrument territory.** An implant can only show what a cooled telescope saw.

### 3.4 Visible (about 400 to 700 nm)

- *Naked eye:* 1 arcmin, magnitude 6 to 6.5, three cone types.
- *What biology allows:* eagles resolve 132 to 143 cycles per degree [S28b], about twice the best
  human eye; diffraction at a 7 mm pupil would allow about three times (section 1). A fourth cone
  type exists in some women who carry a variant red or green opsin gene; functional four-colour
  vision has been shown in very few of them (one strong case, subject cDa29) [S29] (**People**,
  rare). People also see polarized light faintly, as Haidinger's brushes, through the macular
  pigment [S30] (**People**, natural).
- *Embedded:* efficient single-photon sensors and image intensifiers gain the 3.5 magnitudes of
  section 2. Brain input is the bottleneck, not the sensor: the PRIMA implant has 378 pixels and
  significantly improved letter-reading acuity in people who had lost central vision to macular
  degeneration (a small study without a control group) [S35]; a 96-electrode array in the visual
  cortex let a blind volunteer recognise some letters [S36]; an optogenetic therapy plus goggles let
  a blind man locate and count objects [S37] (all **People**). So today's realistic model is an
  **overlay through the eye** (a display) with direct brain input far rougher.
- *Telescopic eye:* sharper than about 5 arcsec needs an opening wider than an eyeball. Zooming
  past what the opening allows: **Forbidden** (the "enhance" of television).
- *Ground versus space:* open on Earth and Mars; in space the daytime sky is black and stars do not
  twinkle.
- *Verdict:* **Sound.**

### 3.5 Ultraviolet (10 to 400 nm)

- *Sky:* hot young stars blaze; the Sun's flares and corona; on airless worlds, a black sky full of
  blue-white stars.
- *Biology:* the eye's lens blocks ultraviolet. People without a lens (aphakia) see it: measured to
  314.5 nm, with the lens costing about 4 log units (ten thousand times) of sensitivity at 350 nm
  [S31] (**People**). Ultraviolet also injures the retina (an action spectrum was measured in
  aphakic monkeys [S31b]), so an "evolved" ultraviolet eye pays in damage unless the sensor is not
  the retina.
- *Detectors:* silicon carbide, gallium nitride and aluminium gallium nitride photodiodes, which
  ignore visible light; Curiosity's ultraviolet sensor uses silicon carbide photodiodes in six bands
  from 200 to 380 nm [S8]. Below roughly 110 nm no window material transmits, and imaging needs
  grazing or multilayer mirrors (standard physics).
- *Sharpness:* excellent: 11 arcsec through 7 mm at 300 nm.
- *Ground versus space:* Earth: ultraviolet C (100 to 280 nm) is completely filtered and most
  ultraviolet B (280 to 315) is absorbed [S4]. Mars: no ozone layer to speak of; ultraviolet down to
  200 nm is measured at the surface [S8], so ultraviolet C, which WHO calls "the most damaging type"
  [S4], reaches the ground there; Cockell and colleagues model the DNA-damaging dose [S7]. Space:
  everything, though interstellar hydrogen swallows light shorter than 91.2 nm over short distances,
  so the extreme-ultraviolet sky is nearly dark beyond the nearest stars (standard astronomy).
- *Verdict:* **Sound**, and also a **survival sense** (section 6).

### 3.6 X-rays (about 0.1 to 100 keV)

- *Sky (space only):* the Sun, whose flares are classed by their X-ray brightness (X class is at
  least 10^-4 W/m^2 in the 0.1 to 0.8 nm band [S14]); Scorpius X-1, the brightest steady X-ray
  source after the Sun, at about 2 x 10^-7 erg per square centimetre per second (2 to 10 keV),
  about 8 times the Crab Nebula [S13].
- *Detectors:* silicon chips for soft X-rays; cadmium telluride and cadmium zinc telluride for
  hard X-rays, which work at room temperature; scintillator crystals read by silicon
  photomultipliers (standard). Soft X-rays stop in the skin and in a suit, so the sensor must sit
  on the outside (estimate).
- *How faint (computed):* Scorpius X-1 delivers about 25 photons per square centimetre per second
  at 5 keV; the Crab about 3. A 10 square centimetre patch counts Scorpius X-1 at about 250 a
  second: an unmistakable sense.
- *How sharp:* X-rays cannot be focused by a lens (their refractive index is almost exactly 1).
  Pictures come from (a) grazing-incidence mirrors with long focal lengths: Einstein Probe's
  follow-up telescope, 1.6 m, 30 arcsec [S12]; (b) lobster-eye micropore optics: Einstein Probe's
  wide-field telescope, focal length **375 mm**, 300 square degrees per module, **5 arcmin** [S12];
  (c) coded masks: a 1 mm hole pattern 20 cm in front of a detector gives about 17 arcmin
  (computed). **So a head-sized X-ray eye at 5 to 20 arcmin is sound physics** (**Far** in
  engineering, near in principle). Arcsecond X-ray vision needs metres of optics: a linked
  instrument.
- *Ground versus space (computed from NIST attenuation for air [S1]):* Earth's air column is
  about 1,033 g per square centimetre: nothing gets through. Mars's is about 17 g per square
  centimetre (636 Pa / 3.73 m/s^2 [S2]); straight overhead it passes nothing at 10 keV, 0.2% at
  30 keV, 3% at 50 keV, 7% at 100 keV. Space: everything.
- *A survival use:* flare X-rays arrive in 8.3 minutes (light time, computed); the dangerous
  protons follow from about 10 to 20 minutes to many hours later [S14]. **"The Sun flashed: get to
  the shelter" is a real survival sense** in space and on Mars, which has no global magnetic field
  (section 6).
- *Verdict:* counting and direction-finding: **Sound** (space, and Mars for hard X-rays). Head-sized
  imaging: **Far** but sound. Arcseconds: linked instruments.

### 3.7 Gamma rays (above about 100 keV)

- *Sky:* gamma-ray bursts, solar flares, pulsars; and **the ground itself** on airless or thin-air
  worlds, which glows in gamma lines when cosmic rays strike it. Orbiting gamma-ray and neutron
  spectrometers on Mars Odyssey found water ice in the upper metre of Mars in 2002, confirmed by
  the Phoenix lander in 2008 [S16].
- *Detectors:* scintillator crystals with silicon photomultipliers, cadmium zinc telluride;
  direction to degrees by Compton scattering or masks (standard). Gamma rays pass through the body,
  so a detector can sit anywhere, and the body's own shadow hints at direction (estimate).
- *Ground versus space (computed from [S1]):* Earth: blocked. Mars, straight overhead: 23% at
  500 keV, 34% at 1 MeV, 71% at 10 MeV (scattered photons lose their direction). Space: open.
- *Very high energy gamma rays from Earth's ground:* seen only indirectly, through the faint blue
  flash of a particle shower in the air: about 100 photons per square metre per TeV, spread over a
  pool about 120 m across, lasting about 2 nanoseconds; telescopes need mirrors of about 10 square
  metres [S15]. A 7 mm pupil collects about 0.004 of those photons (computed). **Seeing them by
  eye, augmented or not: Forbidden.**
- *Seen with the naked eye in space:* astronauts outside Earth's magnetic shelter see flashes of
  light caused by cosmic rays passing through their eyes, first reported after Apollo 11 and
  studied on the space station by the ALTEA helmet [S11] (**People**, natural).
- *Verdict:* counts, rough direction and **prospecting** (ice, metal ores) on airless worlds:
  **Sound.** Sharp gamma pictures: linked instruments or **Forbidden** at body size.

### 3.8 Beyond light

- **Neutrinos:** Super-Kamiokande holds about 50,000 tonnes of ultra-pure water to catch them
  [S64]. A body: **Forbidden.**
- **Gravitational waves:** LIGO's arms are 4 km long and sense a change about 1/10,000 of a proton's
  width [S65]. A body: **Forbidden.**
- **Dark matter:** no one knows what it is. **Forbidden** (unknown physics).
- An implant can still *show* what such instruments report: a linked overlay, **Sound**.

---

## 4. Crew as one instrument: interferometry

Several sensors spread apart and combined act like one dish as wide as their spread, for
sharpness (not for faintness: the collecting area is still only the sum of the small ones).
Finest detail is about lambda / B, where B is the spread (the baseline).

**Spread needed for 1 arcminute (naked-eye sharpness), computed:**

| Wavelength | Spread for 1 arcmin |
|---|---|
| 10 m (30 MHz) | about 34 km |
| 1 m (300 MHz) | about 3.4 km |
| 21 cm (hydrogen) | about **720 m** |
| 1 cm | about 34 m |
| 1.06 mm (Big Bang glow) | about **3.6 m** |
| 100 micrometres | about 0.34 m (one head-sized optic does it) |

For 1 arcsecond at 21 cm: about 43 km. For a thousandth of an arcsecond: about 43,000 km, more
than Earth is wide (computed).

**This is real.** LOFAR combines simple dipoles (its low-band antennas cover 10 to 90 MHz) across
Europe with baselines up to about 1,500 to 2,000 km, reaching about 1 arcsecond at 30 MHz [S18].

**What a crew array needs (computed and estimate):**
- *Timing:* to a fraction of one wave cycle. At 1.42 GHz a cycle is 0.70 nanoseconds, so about
  70 picoseconds. That needs a shared reference signal from the ship or very good clocks.
- *Data:* each person streams raw samples: 100 MHz of bandwidth at 2 bits per sample, two
  polarizations, is about 800 megabits per second per person.
- *Sources:* bright ones only (the Sun, Jupiter's bursts, the hydrogen glow, with long waits the
  brightest radio stars), because a few small antennas add up to little area.

**Optical (visible) interferometry with implants:** light's phase cannot be recorded and copied
without adding noise, so optical arrays carry the light itself to a combiner and match paths to a
fraction of a micrometre (standard). A proposal to link telescopes through quantum repeaters
exists on paper [S63] (**Theory**). For a crew: **Far.**

---

## 5. Atmospheric windows: what reaches you where

Earth from [S3] [S4] [S5] [S6] and computed attenuation [S1]; Mars from [S2] [S5b] [S8] and
computed attenuation; space has no air, but its plasma blocks the lowest radio.

| Band | Earth's ground | Mars's ground | Space (and the Moon) |
|---|---|---|---|
| Radio below about 3 MHz | blocked (ionosphere) | blocked by day, partly open at night (estimate) | open above about 20 kHz near Earth's orbit |
| Radio 3 to 10 MHz | blocked | open by day above about 3 to 4 MHz | open |
| Radio 10 to 30 MHz | troubled | open | open |
| Radio 30 MHz to 30 GHz | **open** | open | open |
| Millimetre, 30 GHz to 1 THz | windows at high dry sites only | probably open (estimate) | open |
| Far infrared | blocked (faint windows at dry sites) | partly open (estimate) | open |
| Thermal infrared | one window, 8 to 13 micrometres, bright sky; 3.5 to 4 clear | mostly open outside carbon dioxide bands (estimate) | open |
| Near infrared | J, H, K windows clear | open, dust aside | open |
| Visible | **open** | open, dusty | open |
| Ultraviolet A (315 to 400 nm) | open | open | open |
| Ultraviolet B (280 to 315 nm) | mostly absorbed | **open** | open |
| Ultraviolet C (200 to 280 nm) | fully absorbed | **open** (measured to 200 nm) | open |
| Below 200 nm | absorbed | absorbed by carbon dioxide (estimate) | open, apart from interstellar hydrogen below 91.2 nm |
| Soft X-rays, below about 20 keV | blocked | blocked | open |
| Hard X-rays, 30 to 100 keV | blocked | 0.2% to 7% overhead (computed) | open |
| Gamma, 0.5 to 10 MeV | blocked | 23% to 71% overhead (computed) | open |
| Gamma above 100 GeV | only as blue air flashes, big mirrors needed | (thin air: showers reach lower; not worked) | open, but too few photons for any body-sized detector |

**For play (estimate):** standing on Earth an augmented person gains near infrared, heat, a blurry
radio sense and many more stars, but never X-rays or gamma; on Mars they add hard ultraviolet, a dim
hard X-ray and gamma sky and low radio; in space every band opens, and so do its dangers.

---

## 6. Survival senses beyond the sky

Each row: why a normal person misses it, the real sensor, whether it can be embedded, and what it
reports. "Embed" means in the body; "on" means worn at the skin or in the suit.

| Hazard | Why people miss it | Real sensor | In or on the body? | What it reports |
|---|---|---|---|---|
| **Ionizing radiation** | nothing is felt until sickness; in space only stray light flashes [S11] | silicon diodes, scintillators; an implantable MOSFET dosimeter (a glass capsule 20 mm by 2.1 mm) was FDA-cleared for radiotherapy in the 2000s, one clearance dated 13 November 2008 [S55]; neutrons need their own detector (standard) | **Embed** (shown in people); counters on the suit | dose rate and total, particle kind; with the X-ray sense, a flare warning. Real numbers: Mars surface about 0.67 mSv a day, the cruise to Mars about 1.8 [S9]; the fleet's drum is designed for 5 mSv a year [S66] |
| **Ultraviolet** | sunburn and snow blindness show up hours later | silicon carbide or gallium nitride photodiodes [S8] | on (skin, helmet) | ultraviolet index, dose to skin and eyes; far harsher on Mars, where ultraviolet C reaches the ground (section 3.5) |
| **Carbon monoxide** | colourless and odourless [S57] | electrochemical cell (standard); in the blood, pulse CO-oximetry through the skin, screening-grade only: it missed about 17% of people with critically high levels in one study [S56] | on; a blood sensor could be embedded (**Far**, estimate) | parts per million in air (danger to life at 1,200 ppm [S57]); carbon monoxide in the blood |
| **Low oxygen** | no warning at all: in 1992 to 2002, 80 people died in US nitrogen asphyxiation accidents [S58]; at 8 to 10% oxygen people pass out before they can act [S58b] | galvanic or optical oxygen cells (standard); an injectable tissue-oxygen sensor (Profusa Lumee, CE marked 2016 and 2020, current status unclear) [S54] | **embed** (tissue oxygen, near engineering); on (air) | oxygen percentage (deficient below 19.5% [S57]), tissue and blood oxygen |
| **Too much carbon dioxide** | felt as breathlessness, but late | infrared (NDIR) or photoacoustic cells (standard) | on | parts per million (danger to life at 40,000 ppm [S57]) |
| **Hydrogen sulphide** | smell fails at about 100 ppm, exactly when it gets dangerous [S59] | electrochemical cell | on | parts per million |
| **Pressure, suit or hull breach** | ears feel change, not level | MEMS barometer (standard); CardioMEMS, a battery-free pressure sensor implanted in the lung artery, FDA-approved 2014 [S52] | **embed** (shown) or on | absolute pressure, rate of change, decompression risk |
| **Gas leaks** | hissing above hearing | ultrasonic microphones: escaping gas is turbulent and hisses ultrasonically, detectors listen near 38 to 42 kHz [S60] | on | direction to a leak (in air; in vacuum, only through the structure, estimate) |
| **Heat and cold strain** | skin reads the surface, not the core | thermistors; a thermal camera (section 3.3) | embed (core temperature) and on | core temperature, heat or cold strain, hot surfaces at a distance |
| **Magnetic field** | no human sense | Hall and magnetoresistive chips (phones); the brain learns a new compass sense from a vibrating belt [S42] (**People**) or a cortex implant [S41] (**Animals**); fingertip magnets let people feel fields, with reported failures [S43] (**People**, anecdotal) | embed or on | heading, field strength. **Mars has no global field** (under 0.5 nT at the equator, only patches of magnetized crust [S62]) and the Moon none, so this sense is planet-specific (a star tracker is the universal one) |
| **Infrasound** (below 20 Hz) | below hearing | microbarometers sensing a few millipascals; the global test-ban network hears volcanoes, meteors and storms [S61] | on; arrays need spread (a crew array again) | distant eruptions, avalanches, storms, blasts |
| **Ultrasound** (above 20 kHz) | above hearing | MEMS microphones; bone-conducted ultrasound is heard by people, even some deaf people [S45] (**People**) | on | leaks, failing bearings, animals |
| **Thin or no air for sound** | sound on Mars is weaker and travels at two speeds about 10 m/s apart, below and above 240 Hz [S10]; in vacuum there is nothing to hear | microphones and amplification; contact microphones | on | amplified sound on thin-air worlds; vibration through what you touch in vacuum |
| **Radio and microwave burns** | no sense until tissue heats | radio-frequency exposure meters (standard) | on | power density against exposure limits; ties to the radio sense (section 3.1) |
| **The body's own state** | fatigue and confusion hide hypoxia and heat illness | implanted glucose sensor lasting a year (Eversense 365, FDA 2024) [S53]; implanted pressure (CardioMEMS) [S52]; tissue oxygen [S54] | **embed** (shown in people) | blood sugar, blood pressure, oxygen, core temperature, early warnings |
| **Ground composition** | invisible | gamma and neutron spectrometers (section 3.7) [S16] | on (or carried) | water ice and ores beneath the feet, airless or thin-air worlds |

**Worth building first (estimate):** dose plus flare alarm, the four gases, pressure and leaks,
ultraviolet dose, and the body's own alarms. Each answers a way real people die without warning,
each has a real sensor, and each teaches something true. The fleet's design already calls for a gas
meter and thermal camera that reveal carbon monoxide, carbon dioxide and heat, with a plain toggle
too (docs/design/fire-props-and-combustion.md section 6, answer 1).

---

## 7. Power, heat and getting a sense into the brain

- **Power.** A resting body sheds about 60 to 180 W of heat in all [S24], but harvesting it is
  feeble: the best body-heat generators give about 20 to 35 microwatts per square centimetre [S24].
  Real implants are powered or recharged through the skin by a worn unit: a cochlear implant has an
  outer transmitter and an inner receiver [S44], and the outer part also powers the inner one across
  the skin (well known; not quoted from [S44]). So a realistic implant set has a worn power pack
  (estimate).
- **Heat.** The standard for active implants limits their outer surface to 2 degrees C above body
  temperature; one study found about 1 W could be shed before reaching that limit for the device
  shape it tested [S23]. A Lepton-class thermal camera at 150 mW [S22] fits in that budget; a
  cryocooler does not (estimate).
- **Into the brain, three real routes:**
  1. *A display through the eye* (false colour laid over normal sight, the way astronomers colour
     invisible-band pictures): sharp and **Sound** today.
  2. *Through another sense* (sensory substitution): a compass belt [S42]; rats learned infrared
     through a touch-cortex implant [S40]; blind rats navigated by a compass wired to visual cortex
     [S41]; blind experts echolocate using what is normally visual cortex [S46]. The brain adopts new
     senses (**People** and **Animals**).
  3. *Directly into the visual cortex or retina:* real but coarse today (96 electrodes [S36], 378
     pixels [S35]). Full-resolution new senses this way: **Far.**

So "seeing radio" realistically means the implant paints the radio data as colours over normal
sight, or as a tone or a touch.

---

## 8. A proposed implant ladder

Five tiers. Tier 1 has two meanings worth keeping apart: **natural variation and known gene
variants** (already in some humans) and **engineered genes** (shown only in animals so far).

- **Tier 0, naked human.** Visible 400 to 700 nm, 1 arcmin, magnitude about 6; hearing about 20 Hz
  to 20 kHz (standard); no sense of carbon monoxide, low oxygen, radiation, ultraviolet dose or
  magnetism.
- **Tier 1, evolved.** Within biology's physics:
  - up to about two to three times sharper sight (eagles reach about twice the human limit [S28b];
    the pupil allows about three times);
  - a fourth cone type (rare in women today [S29]; added by gene therapy in monkeys [S39]);
  - ultraviolet down to about 315 nm with a clear lens, at the cost of retinal damage [S31] [S31b];
  - trained echolocation [S46] and trained underwater sight (Moken children see about twice as sharply
    underwater by constricting their pupils [S47]);
  - inherited tolerance of thin air (the Tibetan EPAS1 variant, from Denisovans [S48]) and longer
    breath-holds (Bajau sea nomads' larger spleens [S48b]).
  - **Biology's walls:** a visual pigment tuned much past about 1 micrometre would be set off by the
    eye's own warmth (Barlow's idea, tested by Luo and colleagues [S50]); the eye's water blocks
    beyond about 1.4 micrometres [S51]; a warm body cannot have a thermal-infrared eye inside it
    (a pit-organ-style membrane would have to be grown, **Far**); diffraction at pupil size.
- **Tier 2, embedded senses** (in or on a body, apertures up to head size): near infrared to about
  1.7 micrometres; a thermal camera behind a germanium window; ultraviolet photodiodes and imager;
  X-ray and gamma counters (space, and Mars for hard X-rays and gamma); a millimetre horn (space);
  skin or suit radio antennas; dosimeter; gas, pressure, ultrasound, magnetic and body sensors.
  **Sound**, mostly near engineering.
- **Tier 3, linked instruments.** The implant shows what the ship's, a satellite's or a ground
  array's instruments see (any band, any sharpness they can reach); crew arrays for radio and
  millimetre sharpness (section 4). **Sound.**
- **Tier 4, beyond physics.** Section 9. Magic, if anything.

**The ladder per sense:**

| Sense | Tier 0 | Tier 1 evolved | Tier 2 embedded | Tier 3 linked | Forbidden at body size |
|---|---|---|---|---|---|
| Visible sharpness | 1 arcmin | about 0.3 to 0.5 arcmin | 5.5 arcsec with a 25 mm optic | arcseconds and finer | zoom past the opening's limit |
| Faint stars | magnitude 6 | small gain | magnitude 9 to 12 | any depth | none |
| Colour | 3 cones | 4 cones; UV to 315 nm at a cost | any number of bands as false colour | | |
| Near infrared | lasers only, faintly | none | to 1.3 micrometres at the retina, 1.7 at the surface; 0.6 to 1.3 arcmin | telescopes | |
| Thermal infrared | radiant heat on skin | none | surface camera, 2 to 6 arcmin; terrain and people | cooled telescopes for the faint sky | (faint sky from an uncooled body: engineering, not magic) |
| Far infrared | none | none | none useful | cooled telescopes | a sharp picture from a body |
| Millimetre | none | none | horn: degrees; Big Bang glow and our motion (space) | crew arrays a few metres apart: 1 arcmin | a sharp picture from one person |
| Radio | none | none | skin or suit antennas: tens of degrees; Sun, Jupiter, Milky Way, hydrogen | crew arrays: 720 m for 1 arcmin at 21 cm | a sharp picture from one body |
| Ultraviolet | none | to 315 nm at a cost | photodiodes and imager, safe | telescopes | |
| X-ray | none | none | counters; head-size masks 5 to 20 arcmin (space) | X-ray telescopes | arcsecond X-ray sight from a head; seeing through walls with no source |
| Gamma | none (light flashes in space) | none | counters, degrees; prospecting | air-flash arrays, space telescopes | seeing TeV air flashes by eye |
| Radiation dose | none | none | implanted dosimeter; flare alarm | ship's space-weather watch | |
| Gases | smell some; CO2 as breathlessness | none | air sensors; blood and tissue sensors | ship air network | |
| Pressure and leaks | ears | none | barometer, ultrasonic leak finder | hull sensors | hearing in vacuum |
| Magnetic | none | none (birds have it, people do not) | magnetometer, where a field exists | planetary maps | a compass with no field |
| Infrasound and ultrasound | 20 Hz to 20 kHz | trained echolocation | microphones, bone-conducted ultrasound | microbarometer arrays | |
| The body itself | thirst, pain | altitude and diving genes | implanted glucose, pressure, oxygen, temperature | medbay | |
| Neutrinos, gravitational waves, dark matter | none | none | none | kiloton and kilometre instruments (data only) | sensing them with a body |

---

## 9. What physics forbids: the candidates for magic

Each with the law that forbids it at body size.

1. **A sharp radio, microwave or far-infrared picture from one person.** Diffraction: the wave is
   about as big as the body (section 1).
2. **Zoom beyond what the opening allows** ("enhance"). Diffraction.
3. **Seeing through a wall or the ground with nothing shining through it.** Passive sight needs
   light that passes through or comes from inside; X-ray sight of a wall needs a source on the far
   side, or a beam that bounces back and doses everyone (estimate, standard radiography).
4. **Seeing something that gives off and reflects nothing in any band.** No signal, no sense.
   (Active sensing, a flashlight, radar, sonar or lidar, is sound but costs power and gives you
   away.)
5. **Seeing a distant star as it is now.** Light takes years to arrive; nothing carries
   information faster (relativity).
6. **Sensing neutrinos, gravitational waves or dark matter with a body** (section 3.8).
7. **Seeing very high energy gamma-ray air flashes by eye** (about 0.004 photons per pupil,
   section 3.7).
8. **A compass on a world with no magnetic field.** Nothing to feel (Mars, the Moon). A sense that
   still points north there would be magic.
9. **Instant senses across the fleet or between stars.** Faster than light: the setting's
   lifeline already lists its own reach as made up (docs/design/game-setting-and-intro.md 2.5,
   item 2).
10. **Sensing thoughts or a life force at a distance.** No known physical carrier (estimate).

**Not forbidden, only hard** (keep out of the magic list): a faint thermal-infrared sky (needs a
cooled sensor on the suit), head-sized X-ray imaging, crew interferometry, a grown pit-organ, gene
therapy for new colours, high-resolution brain input.

---

## 10. Where the premise touches open questions (not decided here)

1. **Body mods are lost at respawn.** The setting's table (game-setting-and-intro.md 2.4) says
   implants, augments, cybernetics and genetic modifications are "Gone. They were added to the
   body, not born in the genes ... A mod can be fitted again at its own cost." If implants are what
   keep a person alive somewhere new, a respawned body wakes without them. The respawn design's
   one device, "the modes differ by what the fleet issues you, never by physics"
   (respawn-and-revival.md 1.3), offers a frame: crew issue could refit a standard implant set at
   the respawner in Simplified and Realistic, and in Hardcore your implants are your own kit. That
   is his call.
2. **What "evolved" means.** The same table keeps what is "born in the genes" ("The fleet grows
   you from your genes"). Evolved traits that are heritable (tier 1's natural variants) would
   survive respawn under that rule; "genetic modifications" are listed as lost. The setting needs
   one sentence saying whether the fleet's "evolved" humans carry their gifts in the genes (kept)
   or had them added (lost).
3. **The lifeline and implants.** A mind running on brain and lifeline at once implies something
   in the body that links to it. An implant is the natural place for that in the fiction, but the
   lifeline itself is listed as made up (game-setting-and-intro.md 2.5). If an implant carries the
   lifeline, that part of the implant is made up too, and the "What is made up in this game" page
   should say so. Not decided.
4. **Magic** (respawn-and-revival.md 4.2, options M1 to M4, awaiting his answers). The physics-sound
   senses never need magic. The forbidden list in section 9 is exactly where his "For things
   impossible with technology we can use magic" would land: under M2 as devices nobody aboard
   understands, under M3 only in worlds with magic on, under M4 only in the Arena and play halls.
   Under any option the marks of respawn-and-revival.md 4.5 apply.
5. **Two realities.** What the game shows as a real sense must stay true
   (docs/design/two-realities.md): the readouts can teach diffraction, atmospheric windows, dose
   and the gases that kill without warning. The dual-mode rule applies: each sense gets a full
   realism mode and a simplified mode, and every gear-gated sense also gets a plain toggle
   (fire-props-and-combustion.md section 6).
6. **The vision filters already planned** (universe-scale.md, "Vision filters"): this note supplies
   their rules, per band: what can be seen where (section 5), how sharp (section 1), how faint
   (section 2), and which views only linked instruments can give (section 8).

---

## Sources

All read 2026-12-08. "(page)" means the page itself was read; "(abstract)" means only an abstract
or search-engine summary was read.

- **[S1]** NIST, X-Ray Mass Attenuation Coefficients, "Air, Dry (Near Sea Level)", Hubbell and
  Seltzer tables. https://physics.nist.gov/PhysRefData/XrayMassCoef/ComTab/air.html (page). Values
  used, cm^2/g: 10 keV 5.120; 20 keV 0.7779; 30 keV 0.3538; 50 keV 0.2080; 100 keV 0.1541; 200 keV
  0.1233; 500 keV 0.08712; 1 MeV 0.06358; 2 MeV 0.04447; 10 MeV 0.02045. Mars's carbon dioxide air
  is treated as similar (estimate).
- **[S2]** NASA NSSDC, Mars Fact Sheet, "Last Updated: 19 May 2025".
  https://nssdc.gsfc.nasa.gov/planetary/factsheet/marsfact.html (page). Surface pressure "6.36 mb at
  mean radius (variable from 4.0 to 8.7 mb depending on season)"; gravity 3.73 m/s^2; carbon
  dioxide 95.1%.
- **[S3]** Caltech IPAC, "Infrared Windows" table (undated).
  https://www.ipac.caltech.edu/Outreach/Edu/Windows/irwindows.html (page). J, H, K "high"
  transparency; N band "8 - 9 microns and 10 -12 microns: fair", sky "very high" brightness;
  330 to 370 micrometres "very low".
- **[S4]** World Health Organization, ultraviolet radiation fact sheet (21 June 2022) and questions
  and answers. https://www.who.int/news-room/fact-sheets/detail/ultraviolet-radiation (abstract).
  Ultraviolet C "is completely filtered by the atmosphere and does not reach the earth's surface";
  "all UVC and approximately 90% of UVB radiation is absorbed".
- **[S5]** Jester and Falcke, "Science with a lunar low-frequency array", arXiv:0902.0493 (2009),
  and Klein-Wolt et al., "Radio astronomy with the Lunar Lander", arXiv:1209.3033 (2012)
  (abstracts): Earth's ionospheric cutoff "a varying 3-10 MHz at normal incidence"; "below ~10 MHz
  it is not possible to perform radio astronomy from Earth"; severe turbulence at 10 to 30 MHz.
- **[S5b]** MARSIS (Mars Express radar) documentation and Gurnett and colleagues, ESA Planetary
  Science Archive,
  https://archives.esac.esa.int/psa/ftp/MARS-EXPRESS/MARSIS/MEX-M-MARSIS-3-RDR-AIS-V1.0/DOCUMENT/MARSIS1-0.PDF
  (abstract): Viking-era peak "about 10^5 cm^-3", "a plasma frequency of about 2.8 MHz";
  subsolar peaks "2.3 x 10^5 and 1.5 x 10^5 cm^-3 ... 4.3 MHz and 3.4 MHz".
- **[S6]** ESO, "ALMA Receiver Bands", https://www.eso.org/public/teles-instr/alma/receiver-bands/,
  and Nature Astronomy feature on Band 1 (abstract): bands from 35 to 950 GHz, "band 1, starting at
  wavelengths of 8.5 mm, to band 10, ending at 0.3 mm"; top bands usable about half the time.
- **[S7]** Cockell et al., "The Ultraviolet Environment of Mars: Biological Implications Past,
  Present, and Future", Icarus 146, 343 to 359 (2000).
  https://faculty.washington.edu/dcatling/papers_mine/Cockell_Catling2000.pdf (abstract): present
  DNA-weighted irradiances "3.5-fold higher than they may have been on early Mars".
- **[S8]** Curiosity REMS ultraviolet sensor, NASA Planetary Data System atmospheres node.
  https://pds-atmospheres.nmsu.edu/data_and_services/atmospheres_data/MARS/curiosity/rems_uv.html
  (abstract): first in-situ ultraviolet measurements at Mars's surface, six bands from 200 to
  380 nm, silicon carbide photodiodes.
- **[S9]** Hassler et al., "Mars' Surface Radiation Environment Measured with the Mars Science
  Laboratory's Curiosity Rover", Science, published 9 December 2013; SwRI press release the same
  day. https://www.swri.org/press-release/swri-scientists-publish-first-radiation-measurements-surface-mars
  (abstract): 0.67 mSv a day on the surface (August 2012 to June 2013), about 1.8 mSv a day in
  cruise.
- **[S10]** Maurice et al., "In situ recording of Mars soundscape", Nature 605, 653 to 658 (2022),
  https://doi.org/10.1038/s41586-022-04679-0, and NASA JPL news (abstract): "two distinct values for
  the speed of sound that are about 10 m s^-1 apart below and above 240 Hz". The paper has a
  published author correction, not read.
- **[S11]** NASA, "Seeing cosmic rays in space"
  (https://www.nasa.gov/wp-content/uploads/2021/11/seeingcosmicraysinspace.pdf) and ESA, "Radiation
  and life" (abstract): flashes first reported after Apollo 11; the ALTEA helmet's six particle
  detectors and EEG on the space station (Christer Fuglesang, December 2006).
- **[S12]** NASA HEASARC, Einstein Probe mission page, "Last Updated: 19-Nov-2026".
  https://heasarc.gsfc.nasa.gov/docs/heasarc/missions/einstein_probe.html (page). Wide-field
  telescope: "0.5–4 keV", "300 sq. deg. per module", "5′ FWHM", "375 mm (spherical lobster-eye
  micropore optics)", twelve modules. Follow-up telescope: "30″ at 1 keV", "1.6 m (Wolter Type-I
  nested shell mirrors)". Launched 9 January 2024.
- **[S13]** NASA HEASARC table of the brightest X-ray sources and the Crab unit (abstract): Crab
  2.4 x 10^-8 erg cm^-2 s^-1 in 2 to 10 keV; Scorpius X-1 about 2 x 10^-7, roughly 8 Crab.
  https://heasarc.gsfc.nasa.gov/docs/heasarc/headates/brightest.html
- **[S14]** NOAA Space Weather Prediction Center pages (abstract): solar radiation storms, protons
  arriving "from ~10 minutes (for a 500 MeV proton) to many hours"
  (https://www.swpc.noaa.gov/phenomena/solar-radiation-storm); flare classes, "'X' flares
  (≥10⁻⁴ W/m²)" in "the 0.1 – 0.8 nm spectral band"
  (https://www.swpc.noaa.gov/phenomena/solar-flares-radio-blackouts); 10.7 cm solar flux "below 50
  s.f.u., to above 300 s.f.u." over a cycle (https://www.swpc.noaa.gov/phenomena/f107-cm-radio-emissions).
- **[S15]** Völk and Bernlöhr, "Imaging Very High Energy Gamma-Ray Telescopes", arXiv:0812.4198
  (2009), and related reviews (abstract): light pool "about 120 m radius", "roughly 100 photons per
  square metre per TeV", most light "within 2 ns", mirrors "about 10 m^2".
- **[S16]** Boynton et al., Science (2002), Mars Odyssey gamma-ray spectrometer; Feldman et al.,
  neutron spectrometer; JPL PIA21848 (2017)
  (https://www.jpl.nasa.gov/images/pia21848-analysis-sharpens-mars-hydrogen-map-hinting-equatorial-water-ice/)
  (abstract): hydrogen and ice in the upper metre; Phoenix confirmed water ice in 2008.
- **[S17]** Fixsen, "The Temperature of the Cosmic Microwave Background", arXiv:0911.1955 (2009):
  "2.72548 ± 0.00057 K". Planck Collaboration, "Planck 2018 results. I", arXiv:1807.06205:
  "v = (369.82 ± 0.11) km s⁻¹"; dipole amplitude 3.36 mK (abstracts).
- **[S18]** van Haarlem et al., "LOFAR: The LOw-Frequency ARray", arXiv:1305.3550 (2013), and
  related papers (abstract): low-band antennas are simple dipoles for 10 to 90 MHz; baselines up to
  about 1,500 to 2,000 km; "~1'' at 30 MHz".
- **[S19]** L. J. Chu, "Physical limitations of omni-directional antennas", Journal of Applied
  Physics 19 (1948), as summarised in later sources (abstract): Q ≥ 1/(ka)^3 + 1/(ka) for a lossless
  antenna; "Decreasing the size of the resonator increases its Q".
- **[S20]** Werber, Schwentner and Biebl, "Investigation of RF transmission properties of human
  tissues", Advances in Radio Science 4, 357 to 360 (2006). https://ars.copernicus.org/articles/4/357/2006/
  (page): "a transmission loss between 30 dB around 100 MHz and 65 dB around 900 MHz".
- **[S20b]** Wang, Foley and Zhou, "An Analytical Framework for Frequency-Dependent
  Electromagnetic Power Absorption in Biological Tissues", arXiv:2604.06225 (27 March 2026)
  (abstract page read): "higher frequencies shifting the power budget from reflection-limited
  coupling toward highly superficial absorption".
- **[S21]** NASA Radio JOVE project, https://radiojove.gsfc.nasa.gov/ (abstract): Jupiter's
  decametric emission between about 10 and 40 MHz, the project's receiver tuned near 20.1 MHz,
  dipole antennas.
- **[S22]** Teledyne FLIR, Lepton product page. https://oem.flir.com/products/lepton/ (page):
  "Thermal sensitivity <50 mK"; "150 mW typical, 5 mW standby mode, and 650 mW shutter activation
  (0.5 sec)"; "10.5 x 12.7 x 7.2 mm excluding 160° lens"; Lepton 3.5 160 x 120, 12 micrometres,
  57 degrees.
- **[S23]** ISO 14708-1 (active implantable medical devices; confirmed 2019) heat clause, and a
  mini-pig heat-dissipation study summarised at implantable-device.com (abstract; the standard
  itself is paid and was not read): outer surface heating limited "to 2ºC above normal body
  temperature"; "approximately 1W can be dissipated before reaching the 2ºC temperature increase
  limit" for the device tested.
- **[S24]** Reviews of body-heat thermoelectric harvesting, including Penn State's "High Power
  Density Body Heat Energy Harvesting" (OSTI 1572269) (abstract): "up to 35 μW/cm2 in a steady
  state"; about 20 µW/cm^2 when walking; whole-body heat "approximately 60–180W".
- **[S25]** Hecht, Shlaer and Pirenne, "Energy, Quanta, and Vision", Journal of General Physiology
  (1942), PMC2142545 (abstract): "54 to 148 quanta" at the cornea, "5 to 14 quanta actually absorbed
  by the retinal rods".
- **[S26]** Isaac Newton Group, WEAVE star counts, from Allen's Astrophysical Quantities.
  https://www.ing.iac.es/Astronomy/instruments/weave/starcounts.html (page). Stars brighter than m
  per square degree at b = 0, 30, 90 degrees, e.g. m = 9: 3.3, 1.3, 0.759; m = 12: 75, 23, 10.
  Whole-sky totals in section 2 are computed by weighting these by sky area in three latitude zones.
- **[S27]** Hipparcos survey completeness, ESA and Observatoire de Paris pages, and Perryman et al.
  (1997) as quoted in later papers (abstract): complete to "V = 7.3 - 9.0 mag depending on the
  Galactic latitude and spectral type".
- **[S28]** Ashraf et al. (2025), "resolution limit" paper, University of Cambridge
  (https://www.cl.cam.ac.uk/~rkm38/pdfs/ashraf2025_resolution_limit.pdf) (abstract): 20/20 is 1
  arcminute; foveal limit about 94 pixels per degree.
- **[S28b]** Reymond, "Spatial visual acuity of the eagle Aquila audax", Vision Research (1985),
  PubMed 4090282 (abstract): behavioural acuity 132 to 143 cycles per degree.
- **[S29]** Jordan, Deeb, Bosten and Mollon, "The dimensionality of color vision in carriers of
  anomalous trichromacy", Journal of Vision 10(8):12 (2010), https://doi.org/10.1167/10.8.12
  (abstract): most carriers are not four-dimensional; one strong candidate, cDa29.
- **[S30]** Temple et al., "Perceiving polarization with the naked eye: characterization of human
  polarization sensitivity", Proceedings of the Royal Society B (2015), PMC4528539 (abstract):
  Haidinger's brushes come from dichroic macular carotenoids.
- **[S31]** Griswold and Stark, "Scotopic spectral sensitivity of phakic and aphakic observers
  extending into the near ultraviolet", Vision Research 32 (1992) (abstract): measured from about
  314.5 nm; the lens reduced sensitivity at 350 nm by about 4 log units.
- **[S31b]** "Action spectrum for retinal injury from near-ultraviolet radiation in the aphakic
  monkey", https://www.osti.gov/biblio/6777726 (abstract only; title is the evidence used).
- **[S32]** Palczewska et al., "Human infrared vision is triggered by two-photon chromophore
  isomerization", PNAS 111(50):E5445 (2014), https://doi.org/10.1073/pnas.1410162111 (abstract;
  see the robots note at the top): "humans can perceive infrared laser emission as visible light";
  photoreceptor sensitivity "paradoxically increases at wavelengths above 900 nm".
- **[S33]** Ma et al., "Mammalian Near-Infrared Image Vision through Injectable and Self-Powered
  Retinal Nanoantennae", Cell 177 (2019), https://doi.org/10.1016/j.cell.2019.01.038 (abstract):
  mice saw near-infrared patterns, compatible with daylight vision, for about 10 weeks.
- **[S34]** Ma et al., "Near-infrared spatiotemporal color vision in humans enabled by upconversion
  contact lenses", Cell (online 22 May 2025), https://doi.org/10.1016/j.cell.2025.04.019 (abstract):
  people detected flashing near-infrared signals and their direction; a trichromatic version;
  works with LED sources, sensitivity still low.
- **[S35]** Holz et al., "Subretinal Photovoltaic Implant to Restore Vision in Geographic Atrophy
  Due to AMD", New England Journal of Medicine (online 20 October 2025), PubMed 41124203; UCL news
  (abstract): 38 implanted, 32 assessed at 12 months; 2 x 2 mm, 378 photovoltaic pixels, 880 nm
  light from glasses.
- **[S36]** Fernández et al., "Visual percepts evoked with an intracortical 96-channel
  microelectrode array inserted in human occipital cortex", Journal of Clinical Investigation
  131(23):e151331 (2021), https://doi.org/10.1172/JCI151331 (abstract).
- **[S37]** Sahel et al., "Partial recovery of visual function in a blind patient after optogenetic
  therapy", Nature Medicine (2021), PubMed 34031601 (abstract): ChrimsonR and goggles; the patient
  "perceived, located, counted and touched different objects".
- **[S38]** Neuralink "Blindsight": FDA breakthrough device designation announced September 2024
  (IEEE Spectrum, TechCrunch, abstract). No peer-reviewed human result was found in this search; a
  designation "does not mean" the device is safe or effective.
- **[S39]** Mancuso et al., "Gene therapy for red–green colour blindness in adult primates", Nature
  461, 784 to 787 (2009), https://doi.org/10.1038/nature08401 (abstract): adult squirrel monkeys
  gained trichromatic behaviour.
- **[S40]** Thomson, Carra and Nicolelis, "Perceiving invisible light through a somatosensory
  cortical prosthesis", Nature Communications 4:1482 (2013), https://doi.org/10.1038/ncomms2497
  (abstract).
- **[S41]** Norimoto and Ikegaya, "Visual Cortical Prosthesis with a Geomagnetic Compass Restores
  Spatial Navigation in Blind Rats", Current Biology (2 April 2015),
  https://doi.org/10.1016/j.cub.2015.02.063 (abstract).
- **[S42]** König et al., "Learning New Sensorimotor Contingencies: Effects of Long-Term Use of
  Sensory Augmentation on the Brain and Conscious Perception", PLOS ONE 11(12):e0166647 (2016)
  (abstract): seven weeks with a north-pointing vibration belt.
- **[S43]** Hameed, Harrison, Gasson and Warwick, "A Novel Human-Machine Interface using Subdermal
  Magnetic Implants", IEEE Cybernetic Intelligent Systems (2010); Harrison, Warwick and Ruiz,
  "Subdermal Magnetic Implants: An Experimental Study", Cybernetics and Systems (2018) (titles and
  secondary reports only; complications from interviews and Wikipedia, anecdotal).
- **[S44]** NIDCD (US National Institute on Deafness and Other Communication Disorders): quick
  statistics, "As of July 2022 ... more than 1 million" cochlear implants worldwide
  (https://www.nidcd.nih.gov/health/statistics/quick-statistics-hearing) and the cochlear implants
  page describing the outer transmitter and inner receiver
  (https://www.nidcd.nih.gov/health/cochlear-implants) (abstract).
- **[S45]** Lenhardt, Skellett, Wang and Clarke, "Human Ultrasonic Speech Perception", Science 253,
  82 (1991) (secondary sources only; science.org not read): bone-conducted ultrasound carrying
  speech heard by some profoundly deaf listeners.
- **[S46]** Thaler, Arnott and Goodale, "Neural Correlates of Natural Human Echolocation in Early
  and Late Blind Echolocation Experts", PLOS ONE 6(5):e20162 (2011) (abstract).
- **[S47]** Gislén et al., "Superior underwater vision in a human population of sea gypsies",
  Current Biology 13(10):833 (2003) (abstract): pupils of 1.96 mm against 2.50 mm, underwater acuity
  about twice that of European children.
- **[S48]** Huerta-Sánchez et al., "Altitude adaptation in Tibet caused by introgression of
  Denisovan-like DNA", Nature (2014) (abstract).
- **[S48b]** Ilardo et al., "Physiological and Genetic Adaptations to Diving in Sea Nomads", Cell
  173, 569 to 580 (2018), https://doi.org/10.1016/j.cell.2018.03.054, and UC Berkeley news
  (https://news.berkeley.edu/2018/04/19/enlarged-spleen-key-to-diving-endurance-of-sea-nomads/)
  (abstract): Bajau spleens about 50% larger than their non-diving neighbours', tied to a gene
  variant.
- **[S49]** Gracheva et al., "Molecular basis of infrared detection by snakes", Nature 464, 1006 to
  1011 (2010), https://doi.org/10.1038/nature08943 (abstract): pit TRPA1 "the most heat-sensitive
  vertebrate ion channels thus far identified"; detection by "radiant heating of the pit organ,
  rather than photochemical transduction".
- **[S50]** Barlow, Nature (1957), and Luo, Yue, Ala-Laurila and Yau, "Activation of Visual
  Pigments by Light and Heat", Science 332, 1307 to 1312 (2011) (secondary sources only;
  science.org not read): pigments tuned to longer wavelengths have lower thermal activation
  barriers, so more thermal noise. The 2011 analysis is disputed in a 2015 comment.
- **[S51]** Boettner and Wolter, "Transmission of the ocular media", Investigative Ophthalmology 1,
  776 to 783 (1962) (abstract): nine eyes measured through ultraviolet, visible and near infrared;
  total transmittance peaks at about 81% between 600 and 850 nm. The 1.4 micrometre figure in this
  note is water's absorption (estimate), not quoted from this paper.
- **[S52]** US FDA, CardioMEMS HF System, PMA P100045, approved 28 May 2014 (abstract): "battery-free
  implantable sensor" in the pulmonary artery.
- **[S53]** US FDA 510(k) K241335, Eversense 365, cleared 17 September 2024 (abstract): measures
  glucose "for up to 1 year" by a fluorescent indicator on the implanted sensor.
- **[S54]** Fierce Biotech reports on Profusa's Lumee (October 2016 CE mark; January 2020 wireless
  version) and a later Profusa release saying a CE review is "ongoing" (abstract). Current status
  unclear.
- **[S55]** Sicel Technologies DVS implantable MOSFET dosimeter: FDA 510(k) K083035 (13 November
  2008) and earlier clearances, trade press of the 2000s (abstract): "implantable MOSFET dosimeter"
  in a glass capsule 20 mm by 2.1 mm, permanently implanted at the treated site; the company ceased
  about 2011 (Wikipedia, secondary).
- **[S56]** Studies and a meta-analysis of pulse CO-oximetry (abstract): "approximately 17% of
  subjects with critically elevated blood HbCO levels (ie, HbCO ≥ 15%) were missed"; not accurate
  enough to rule poisoning in or out.
- **[S57]** NIOSH IDLH values: carbon monoxide 1,200 ppm (https://www.cdc.gov/niosh/idlh/630080.html),
  carbon dioxide 40,000 ppm (https://www.cdc.gov/niosh/idlh/124389.html); OSHA oxygen-deficient
  below 19.5% (abstract).
- **[S58]** US Chemical Safety Board, "Hazards of Nitrogen Asphyxiation", safety bulletin (June
  2003), https://www.csb.gov/assets/1/20/sb-nitrogen-6-11-03.pdf (abstract): 85 incidents, 80 deaths,
  1992 to 2002; an exposed person gets no warning and cannot tell that oxygen is low.
- **[S58b]** US Department of Energy safety notice on oxygen-deficient atmospheres, hosted at
  https://ncsp.tamu.edu/reports/DOE2/doe2_0009.htm (abstract): atmospheres of 8 to 10% oxygen or
  less cause unconsciousness so quickly that people cannot protect themselves.
- **[S59]** OSHA, Hydrogen Sulfide hazards, https://www.osha.gov/hydrogen-sulfide/hazards
  (abstract): olfactory fatigue or paralysis at about 100 to 150 ppm; "should not rely on their
  sense of smell".
- **[S60]** "Development and Testing of a Low Cost Ultrasonic Leak Detector", arXiv:2506.04862, and
  industry sources (abstract): turbulent gas through a leak makes broadband ultrasound; detectors
  listen "in a range of 38 to 42 kHz".
- **[S61]** CTBTO, infrasound monitoring,
  https://www.ctbto.org/our-work/monitoring-technologies/infrasound-monitoring, and IMS papers
  (abstract): 60 planned stations; microbarometers flat from 0.02 to 4 Hz, recording "a few
  millipascals"; volcanoes, meteors (Chelyabinsk, 2013), storms.
- **[S62]** Acuña et al., Science 284 (1999), and Connerney et al., GRL 28 (2001), Mars Global
  Surveyor magnetometer pages (https://mgs-mager.gsfc.nasa.gov/) (abstract): Mars "lacks an
  appreciable global magnetic field at present ( < 0.5 nT equatorial surface field)"; strong
  crustal magnetization in the old highlands.
- **[S63]** Gottesman, Jennewein and Croke, "Longer-Baseline Telescopes Using Quantum Repeaters",
  Physical Review Letters 109, 070503 (2012), arXiv:1107.2939 (abstract).
- **[S64]** Super-Kamiokande calibration paper, arXiv:1307.0162 (abstract): "50 ktons of ultra pure
  water".
- **[S65]** LIGO Caltech, "Facts", https://www.ligo.caltech.edu/page/facts (abstract): 4 km arms;
  sensitive to a change "1/10,000th the width of a proton".
- **[S66]** This repository: [Shielding the mothership](../2026-11-13-active-shielding/README.md)
  (2026-11-13), the decided 5 mSv a year behind about 10 t/m^2 of water.

**Files in this note:** this file only.
