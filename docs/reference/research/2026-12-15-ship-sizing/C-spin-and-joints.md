# Spin, the static structure and detachable drums (research 2026-12-15)

Asked by the operator: "How big the static not rotating structure should be. Would it be easier to
just have ring ships without static sections? Could/should the rings/drums be undockable from the
main static ship?" This file collects sourced facts only; it does not design. Every source was read
on 2026-12-15 unless marked otherwise. Arithmetic is marked **derived**. Not engineering advice.

Already sourced elsewhere and not redone here: hoop stress, the 1.3-radii free-body spin-stability
limit, spine loads and Euler buckling (`docs/reference/findings/2026-11-07-drum-limits.md`); the
non-spinning water shield and Globus and Strout 2017 (`docs/reference/research/2026-11-13-mothership-sizes/README.md`,
sections 6 and 7); SP-413's shield-as-reaction-mass line and Kalpana One's wobble weights
(`docs/reference/research/2026-11-13-slag/C-mass-soil-and-heat.md`, C12 and C13). Where a finding
below repeats one of those, it says so.

## Short answer

- **Drum 1's spin is inside what the studies accept, but above the 1975 study's own limit.** NASA
  SP-413 set "<= 1 rpm" (F1), which needs a 895 m radius for 1 g, yet the same study tabulated a
  relaxed case of "0.85 +/- 0.15 g and 1.9 rpm" (F2). Globus and Hall (2017) read the later
  literature as "Up to 2 rpm should be no problem for residents and require little adaptation by
  visitors" (F3). The data behind every limit are thin: "very few subjects, usually 10 or less" (F3).
  SP-413 also warns that frequent changes between a rotating and a non-rotating environment may
  hinder adaptation (F1): that is the commute between a static spine and a drum.
- **Real rotating-to-static joints are small and slow next to a drum.** The ISS Solar Alpha Rotary
  Joint (SARJ) is 3.2 m across, turns once per 90-minute orbit, carries 60 kW, and its race was badly
  damaged within months (F6, F7). Roll rings have been tested at 400 kW (F9). The largest slewing
  bearings built on Earth are about 23 to 30 m (F12). **No flown or tested pressurised rotating seal
  for crew passage was found** (F13, a negative finding); only a NASA concept and a patent propose
  one. No large-scale magnetic bearing record was found; SP-413 itself said a near-frictionless
  bearing "cannot be built now" (F14, F31).
- **The static section in the classic designs is mostly the shield.** In SP-413's Stanford torus
  the non-rotating parts (shield 9.9 Mt, docking module, factory sphere, radiators, main mirror)
  are about 93% of the mass (F21, derived). Docking was at a non-rotating "North Pole" (F20). The
  study gave "no attention in detail" to keeping the spinning torus clear of its shield 1 to 2 m
  away (F21); Kalpana One later called contact "a catastrophic failure mode" and put its shield
  inside the rotating hull instead (F22).
- **Ring ships with no static section have been studied, and the costs are named.** NASA's
  2002 study of an all-rotating Mars vehicle (published 2007) found "Very little (~5%) additional structural or
  propellant mass" and no despun joints (F27), but it must despin to dock, and turning its spin axis
  costs propellant in proportion to the angle (F16). Docking to a spinning port is hard: Orion's
  requirement is a target rotating up to 0.4 deg/s; Drum 1 turns at 11.3 deg/s (F25, derived), and
  mass imbalance moves even a despun port (F24).
- **Counter-rotating pairs are O'Neill's answer to pointing.** O'Neill (1974) paired his
  cylinders for "zero axial angular momentum" so the pair can be kept pointed "without the use of
  thrusters", and spun them up by motors against each other over three years (F15, F33).
- **Detachable drums: no published study found of a populated rotating habitat that undocks from
  a carrier and flies on its own** (F32, a negative finding). The nearest are a NASA concept whose
  ISS centrifuge had "Independent internal separation capability" (F28), Gemini XI's flown tethered
  pair that spun and then released (F29), a student design whose tethered modules retract and dock
  every two months (F30), and a NASA patent with modules circling a non-rotating station (F31).

## Derived numbers for Drum 1 (250 m radius, 1.89 rpm), used below

All **derived** (arithmetic, not sourced): angular rate 0.198 rad/s; rim gravity 0.999 g; rim
speed 49.5 m/s (178 km/h); 11.34 degrees a second; about 994,000 revolutions a year (100,000
revolutions in 36.7 days). Head-to-foot gravity difference for a 1.8 m person: 0.72%. Walking at
1.4 m/s along the spin changes apparent weight by about 2 x omega x v = 0.55 m/s2, 5.7% of g. Per
tonne of mass at the rim: angular momentum 1.24 x 10^7 N m s, kinetic energy 1.22 MJ. For 1 g the
radius is 894 m at 1 rpm and 224 m at 2 rpm.

## Findings

### A. How fast may a drum spin (question 1)

**F1. NASA SP-413 (1977): 1 rpm, and why.** *Space Settlements: A Design Study*, NASA SP-413,
Chapter 3, read from the NASA Ames archive kept by the National Space Society
(https://settlement.nss.org/75SummerStudy/Chapt3.html), study of summer 1975, published 1977, read
2026-12-15.
- Table 3-3, "SUMMARY OF PHYSIOLOGICAL CRITERIA": "Rotation rate | <= 1 rpm" (the HTML table;
  the same row in the transcription gives pseudogravity as "0.95 +/- 0.5 g", which Chapter 4 gives
  as 0.95 +/- 0.05 g).
- "For the conditions of the space colony a general consensus is that not more than several rpm is
  acceptable, and for general population rates significantly greater than 1 rpm should be avoided."
- "Although most people can adapt to rotation rates of about 3 rpm, there is reason to believe that
  such adaptation will be inhibited by frequent, repeated changes of the rate of rotation."
- Why that matters: "colonists living in a rotating system may also have to work in a non-rotating
  environment at zero g to exploit the potential benefits of weightlessness."
- Coriolis at 1 rpm, their example: a person who "jumps off the mid-deck level of the rotating torus
  to a height of 0.55 m (21.5 in.) ... would land about 5.3 cm (more than 2 in.) to one side."

**F2. SP-413 (1977): 895 m for 1 g at 1 rpm, and a relaxed 1.9 rpm case.** Chapter 4
(https://settlement.nss.org/75SummerStudy/Chapt4.html), read 2026-12-15.
- "Obviously only systems with radii of rotation greater than 895 m can lie on the line g= 1 below
  1 rpm."
- "If instead of 0.95 +/- 0.05 g and 1 rpm, the design allows 0.85 +/- 0.15 g and 1.9 rpm some
  interesting possibilities emerge." Their Table 4-2 then lists, for example, a "Single torus, R
  maj=209m" and a "Cylinder with spherical endcaps, R = 236 m, L = 2360 m".
- Derived: Drum 1's 1.89 rpm is the study's relaxed rate, at full 1 g rather than 0.85 g.

**F3. Globus and Hall (2017): up to 2 rpm no problem, 4 rpm with adaptation.** Al Globus (San Jose
State University) and Theodore Hall (University of Michigan), "Space Settlement Population
Rotation Tolerance", *NSS Space Settlement Journal*, June 2017
(https://nss.org/wp-content/uploads/NSS-JOURNAL-Space-Settlement-Population-Rotation-Tolerance.pdf;
the space.nss.org address redirects there), read in full 2026-12-15. A society journal, not
peer-reviewed in the usual sense.
- Recommendations: "1. Up to 2 rpm should be no problem for residents and require little adaptation
  by visitors." "2. Up to 4 rpm should be no problem for residents but will require some training
  and/or a few hours to perhaps a day or so of adaptation by visitors."
- Synthesis of published comfort charts: "At 1g acceleration these combined data show that 2 rpm is
  universally agreed to be good, and up to 4 or even 6 rpm is accepted by most".
- Conclusion: "While the data are not definitive, a survey of the literature strongly suggests that
  free-space settlements can provide comfortable 1g artificial gravity by rotating at up to 4 or
  even 6 rpm."
- Caveats on the data, their list: the studies "have very few subjects, usually 10 or less", "show
  great variability in rotation tolerance from person to person", "have only adult subjects", "are
  only a few weeks or less in duration".
- The earliest data (Graybiel 1960, Pensacola Slow Rotation Room, 4.57 m diameter), as they
  summarise it: "1.71 rpm: very mild symptoms." "2.2 rpm: one subject threw up (he had a history of
  seasickness) but otherwise similar to 1.71 rpm."

**F4. Globus and Hall (2017): visitors and the trip to the axis.** Same source.
- "Visitors may be presumed to start their trip in a non-rotating space vehicle. To enter, one way
  or another people must rotate up to the rate of the settlement, and this will almost certainly
  involve a short radius of rotation at first".
- On radial travel (spokes, lifts): "Near the axis, the acceleration is nearly all Coriolis. For a
  radial ladder or elevator, the Coriolis acceleration is tangential--perpendicular to the
  centripetal--and distorts the sense of vertical."

**F5. Clément, Bukley and Paloski (2015): the limits need revisiting; gradient and Coriolis.**
Gilles R. Clément, Angelia P. Bukley, William H. Paloski, "Artificial gravity as a countermeasure
for mitigating physiological deconditioning during long-duration space missions", *Frontiers in
Systems Neuroscience* 9:92, 17 June 2015, peer-reviewed review
(https://pmc.ncbi.nlm.nih.gov/articles/PMC4470275/), read 2026-12-15.
- "the limits for human adaptation to rotation rate, gravity gradient, and Coriolis and
  cross-coupled accelerations need to be revisited."
- On the 1960s 6 rpm comfort zone: "Recent data indicate that the limit of 6 rpm is overly
  conservative."
- "It is important to note that the magnitude of the Coriolis force is not dependent on the radius
  of the rotating environment."
- Gravity gradient: "It is not known if the gravity gradient has any critical influences on the
  cardiovascular and neurovestibular systems."
- Caution: the same review calls the Stanford torus "O'Neil's 1.8-km radius Stanford torus"; SP-413
  gives a wheel "approximately 1800m in diameter" (F20), so 1.8 km is its diameter.
- Not read: Clément and Bukley's 2007 book *Artificial Gravity* (Springer), which this review cites;
  no open copy was sought past the review.

### B. Rotating-to-static joints in real hardware (question 2)

**F6. ISS Solar Alpha Rotary Joint: 3.2 m, 12 trundle bearings, 60 kW, one turn per orbit.**
Harik, McFatter, Sweeney, Enriquez, Taylor and McCann, "The International Space Station Solar
Alpha Rotary Joint Anomaly Investigation", Proceedings of the 40th Aerospace Mechanisms Symposium,
NASA, 12 May 2010 (https://ntrs.nasa.gov/citations/20100021920), read 2026-12-15.
- "The SARJ completes one full rotation per orbit of the ISS, approximately every 90 minutes."
- "The SARJ is capable of transferring 60 kW of electrical power, spare low power (300 W), and data
  channels across the rotary joint. The total weight of the SARJ is 1161 kg (2561 lb)."
- "The trundle bearings straddle between an inboard and outboard triangular cross-section race
  rings. The race rings are approximately 3.2 meters (10.5 ft) in diameter."
- Derived: about 5,840 turns a year; Drum 1 turns about 170 times as often (994,000).

**F7. The 2007 SARJ damage.** Harik et al. 2010 (F6) and Loewenthal, Allmon, Reznik, McFatter and
Davis, "Space Station Solar Array Joint Repair", 2015 ASTM Rolling Element Bearings Conference,
dated 1 May 2015 (https://ntrs.nasa.gov/citations/20150009489), read 2026-12-15.
- Harik: "Approximately 83 days after its on-orbit installation, one of the two SARJ mechanisms
  aboard the ISS began to exhibit high drive motor current draw."
- Harik, the cause: "most probably been caused by high bearing edge stresses that resulted from
  inadequate lubrication of the rolling contact."
- Loewenthal: "In Oct 2007 the International Space Station (ISS) crew noticed a vibrating camera in
  the vicinity of Starboard Solar Alpha Rotary Joint (SARJ). It had less than 5 months of run time".
- Loewenthal: "one of the 3 bearing tracks of this unconventional bearing had significant spalling
  damage." The repair (grease on the race) was life-tested: it "should extend the life of the SARJ a
  minimum of 18 years on-orbit."

**F8. Roll rings: how power crosses the ISS joints.** Batista, Vise and Young (Honeywell), "Roll
Ring Assemblies for the Space Station", 28th Aerospace Mechanisms Symposium, NASA, May 1994
(https://ntrs.nasa.gov/citations/19940028788), read 2026-12-15.
- "Roll ring technology was baselined by NASA for rotary joints to transfer up to 65.5 kW of power
  for 30 years at greater than 99 percent efficiency."
- "Roll rings are a new technology developed to perform the same function as a slip ring/brush
  assembly, but by means of rolling instead of sliding electrical contact."
- The beta gimbal "transfers 45 kW of solar array power, low power, and signal."
- Signals: "Signal transfer requirements included MIL-STD-1553 data transmission and 4.5 MHz RS250A
  base band color video."

**F9. Roll rings tested to 400 kW.** David D. Renz, "Multi-Hundred Kilowatt Roll Ring Assembly
Evaluation Results", NASA TM-100865, Lewis Research Center, 1988
(https://ntrs.nasa.gov/citations/19880011991), read 2026-12-15.
- "The 400-kW Roll Ring assembly (Fig. 2) consists of eight power rings that make up four 200
  A-500 volt circuits."
- Context: Joosten (F27) names "continuous 100 kilowatt- to megawatt-level power transmission" as
  what split rotating/static vehicles need.

**F10. Beta Gimbal Assembly: the bearing, motor and roll ring module.** David L. O'Brien
(Rocketdyne), "International Space Station Alpha's Bearing, Motor, and Roll Ring Module
Developmental Testing and Results", NASA, May 1994 (https://ntrs.nasa.gov/citations/19940028789),
read 2026-12-15.
- "Under the ISSA program, nominal beta axis rotational rates vary from zero to 0.096 rad/d (five
  degrees per day)."
- "Each bearing set was consists of two 0.45 m diameter angular contact bearings mounted
  face-to-face" (sic). "BMRRM's total mass is 63.5 kg, of which the roll ring is 27.2 kg".

**F11. Fluids across a rotary joint: the station's ammonia coupling.** John A. Costulis (NASA
Langley), "Development of a Rotary Joint Fluid Coupling for Space Station Freedom", NTRS date
December 1991 (https://ntrs.nasa.gov/citations/19920013446), read 2026-12-15.
- Design requirements, verbatim from its list: "20 years of continuous rotation with little or no
  maintenance", ".01 RPM rotation rate", "Flowrates based on 300 KW thermal load", "Leakrate less
  than .018 see/see ( 454 g/yr )" (sic, the OCR).
- "360* rotation capability (100k revs.)" (the asterisk is the OCR of a degree sign).
- Derived: Drum 1 makes 100,000 turns in 36.7 days, 189 times the coupling's 0.01 rpm.

**F12. The largest bearings built on Earth.**
- Huisman, two 30 m slew bearings for Heerema's crane vessel Sleipnir: "These two, 30m diameter,
  bearings are meant for world's largest Tub Cranes" and "The design of the bearings allows for
  inspection of the rollers without disassembly of the bearing." *The Maritime Executive*,
  2017-01-17, trade press reprinting a Huisman release
  (https://maritime-executive.com/corporate/huisman-builds-worlds-largest-bearings), read
  2026-12-15. Huisman's own page was not found.
- Liebherr, 23.4 m: "With an impressive diameter of 23.4 metres", "the segmented slewing bearing,
  made of 68 segments", it "will turn the crane with a lifting capacity of 2,000 tons." Liebherr
  Components newsletter, Edition 3/2024
  (https://www.liebherr.com/en-ca/components/news-and-events/newsletter/2024/edition-3-6481488),
  manufacturer, read 2026-12-15.
- Tunnel boring machines: "With the diameter of almost eight metres and the weight of 44 tons",
  Liebherr release, 25 October 2021
  (https://www.liebherr.com/en-al/n/liebherr-reaches-a-new-milestone-in-tunnelling-26598-4697240),
  manufacturer, read 2026-12-15. A CRCC claim of 8.61 m was seen only in search summaries (low).
- Derived: Drum 1 is 500 m across; a joint at a spine tens of metres across would be several times
  the largest bearing ever built.

**F13. Negative finding: no flown or tested pressurised rotating seal for crew passage.** Searches of
NASA's NTRS ("rotating pressure seal artificial gravity", "rotating seal spacecraft", "despun hub")
and the web found no flight or test hardware. Only proposals:
- NASA concept: the Nautilus-X ISS centrifuge demonstrator's hub, "Hub design utilizes Liquid-metal
  seals with low-rumble/wobble thrust bearings" and "Bearing rotational hardware derived from Hughes
  376 spin-stabilized ComSats". Mark L. Holderman, NASA JSC Technology Applications Assessment Team,
  "NAUTILUS-X Multi-Mission Space Exploration Vehicle", FISO telecon slides, 26 January 2011
  (https://nss.org/wp-content/uploads/NautilusX-Multi-Mission-Space-Exploration-Vehicle.pdf), read
  2026-12-15. Never built.
- Patent: "the rotary seals provide an air-tight juncture between the rotating hub and the stationary
  structure of the habitation module." US 10,099,805 B2, "Artificial gravity system with rotating hub
  that is sealed with rotary seals", inventor Raju Dharmaraj, assignee Boeing Co, filed 2016-02-24,
  issued 2018-10-16 (https://patents.google.com/patent/US10099805B2/en), read 2026-12-15. A patent
  shows a claim, not working hardware.
- In flight, a dual-spin spacecraft does carry power and data (not people) across a spinning joint:
  Galileo's "spin bearing assembly (SBA) whose electrical interfacing uses both slip rings/brushes
  and rotary transformers", with "the electrical interface flight anomaly" discussed. Landano,
  NTRS record 19930046993, 1 February 1993 (https://ntrs.nasa.gov/citations/19930046993),
  **abstract only**, read 2026-12-15.

**F14. Magnetic bearings at scale: proposed, not built large.**
- O'Neill 1974 (F15) on a future option: "near-frictionless (for example, magnetic) bearings between
  a rotating cylinder and its supporting structure, which need not be spun."
- Kalpana One (F22): a swimming pool "maintained in place by electro-magnetic bearings. These
  bearings are similar to the levitation and propulsion systems used in maglev trains, but with much
  lower performance requirements"; "Hotel rooms may be despun and maintained on electro-magnetic
  bearings".
- The largest magnetically suspended spacecraft rim found was a laboratory model: NASA Langley's
  Annular Momentum Control Device, "a rotating annular rim suspended by noncontacting magnetic
  bearings", parameters "3000 ft-lb-sec", "RIM DIAMETER 5.5 ft.", "3000 RPM". Nelson J. Groom,
  "Description of a Laboratory Model Annular Momentum Control Device (AMCD)", NASA, November 1984
  (https://ntrs.nasa.gov/citations/19850005554), read 2026-12-15.
- Negative: no source found naming a largest active magnetic bearing by size or load.

### C. Counter-rotation, pointing and precession (question 3)

**F15. O'Neill (1974): paired cylinders for zero angular momentum, and the precession torque.**
Gerard K. O'Neill, "The colonization of space", *Physics Today* 27(9):32-40, September 1974,
reproduced with permission by the National Space Society
(https://nss.org/the-colonization-of-space-gerard-k-o-neill-physics-today-1974/), read 2026-12-15.
- "A key element in the design of the space colony is the coupling of two cylinders by a tension
  cable and a compression tower to form a system that has zero axial angular momentum and is
  therefore able to maintain its axis pointed toward the Sun without the use of thrusters."
- "Each cylinder's angular momentum is 1.5 x1018 kg2 rad per sec; the torque needed to precess this
  angular momentum once each year is 3 x1011 newton meters" (units as transcribed; read kg m2/s).
- Figure 3 caption: "Nondissipative static forces are used to precess spin angular momenta, so that
  cylinder axes always point toward the Sun."
- "The rotation period is two minutes" (0.5 rpm).

**F16. Turning a spinning vehicle's axis: dL/dt = N, and propellant grows with the angle.** David
Lee (NASA JSC), "Dynamical Considerations for an Interplanetary Human Transport Vehicle Featuring
Nuclear Electric Propulsion and Artificial Gravity via Rotation", attachment in B. Kent Joosten,
*Preliminary Assessment of Artificial Gravity Impacts to Deep-Space Vehicle Design*, JSC-63743,
NASA, February 2007, pp. 96-97 (https://ntrs.nasa.gov/citations/20070023306), read 2026-12-15.
- "for a change to the direction of the rotational axis for a spin stabilized spacecraft, the
  propellant required is proportional to the magnitude of the angular directional change."
- The equation given: "d L=N / dt" (dL/dt = N), "where L is the angular momentum vector of the
  rigid body, and N is the vector sum of torques being applied to the body."
- "To keep angular momentum magnitude constant, the torque must be oriented perpendicular to the
  angular momentum vector."
- On the all-rotating design: "the axis of this large, spinning vehicle - essentially a massive
  gyroscope - must turn."
- Derived (torque = L x turn rate): per tonne at Drum 1's rim, precessing once a year takes 2.5 N m;
  turning the axis 90 degrees in one hour takes about 5,400 N m.

**F17. ISS control moment gyroscopes, for scale.** Gurrisi, Seidel, Dickerson, Didziulis, Frantz
and Ferguson, "Space Station Control Moment Gyroscope Lessons Learned", 40th Aerospace Mechanisms
Symposium, NASA, May 2010 (https://ntrs.nasa.gov/citations/20100021932), read 2026-12-15.
- "Four 4760 Nms (3510 ft-lbf-s) Double Gimbal Control Moment Gyroscopes (DGCMG) ... contain a
  flywheel spinning at 691 rad/s (6600 rpm) and can produce an output torque of 258 Nm".
- "One CMG unexpectedly failed after approximately 1.3 years".
- Saturation is unloaded by thrusters: "The controller commands thruster firings to `desaturate' the
  CMGs".
- Derived: one tonne at Drum 1's rim holds about 2,600 times one ISS CMG's momentum.

**F18. Nautilus-X: a counter-rotating "ring-flywheel" to cancel the centrifuge.** Holderman 2011
(F13's source).
- Listed technologies: "Flywheel torque-offset", "External dynamic Ring-flywheel", "CMG
  cluster(s)".
- Demonstrator goals: "Impart Zero disturbance to ISS micro-gravity environment" and "Potentially
  Off-load duty-cycle on ISS CMGs by introducing constant angular moment to augment GN&C".


**F19. Dual-spin stabilisation relaxes the spin-about-the-largest-axis rule.** Thomas W. Flatley
(NASA Goddard), *Equilibrium States for a Class of Dual-Spin Spacecraft*, NASA TR R-362, March
1971 (https://ntrs.nasa.gov/citations/19710010668), read 2026-12-15.
- "a design rule of thumb for gyroscopically stabilized spacecraft has been that such a body must
  spin about its maximum moment of inertia axis." (after the instability of "the first United States
  artificial satellite")
- "a control concept that promises to relieve this increasingly burdensome constraint ... is known as
  dual-spin stabilization and in its simplest form features a rotor mounted on the nominal spin axis
  of the spacecraft and some type of passive damper."
- With damping on one body, "Five Routhian inequalities necessary and sufficient for stability are
  produced", two of which "impose damper sixe limitations" (sic).
- Bears on the drum-limits finding's open question (a long drum on a non-rotating spine). The
  conditions for a body of a drum's size and flexibility were not extracted; Likins 1967 still not
  read.

### D. Docking with spinning habitats (question 4)

**F20. Stanford torus: a non-rotating dock at the hub; factory and radiator also still.** SP-413,
Chapter 5 (https://settlement.nss.org/75SummerStudy/Chapt5.html), read 2026-12-15.
- "He points to the hub of the wheel and tells you that is where your transport is heading to dock
  with the space colony, explaining that local custom has named the docking area the North Pole."
- "Like the docking area at the North Pole, the fabrication sphere and radiator do not rotate."
- "Passing from the docking module, you see the walls of the central hub moving slowly by you as you
  float freely under zero-g."
- Size: "a 130-m-diam tube bent into a wheel approximately 1800m in diameter."
- Negative: no appendix of Chapter 5 (A to K, all fetched) describes the bearing or seal between the
  non-rotating docking module and the rotating hub.

**F21. Stanford torus: the shield is separate, close, and most of the mass.** SP-413, Chapters 4
and 5, read 2026-12-15.
- Chapter 4: "This much mass cannot be rotated at the same angular velocity as the habitat because
  the resultant structural stresses would exceed the strength of the materials".
- Chapter 4: "the rotating tube would be moving at 87 m/s (194 mph) past the inner surface of the
  shield from which it is separated by only a meter or two." And: "However, no attention in detail
  was given to this problem."
- Chapter 5: "Passive shielding against cosmic rays is a separate, unconnected shell with a gap of
  approximately 1-1/2 m between it and the torus."
- Chapter 5, Table 5-2, masses in tonnes: shield 9,900,000; torus shell 156,000; glass 48,000;
  spokes 2,400; central hub 1,600; docking module 100; fabrication sphere 500; radiators 2,400;
  main mirror 200 (lunar) plus 7 (Mylar). Table 5-3 internal masses total 530,000.
- Derived: non-rotating parts (shield, docking module, factory sphere, radiators, main mirror) about
  9.90 Mt against about 0.74 Mt rotating: 93% of the mass does not spin.

**F22. Kalpana One: hull, shield and radiators all spin; docking at the end caps.** (Only small
interior rooms are despun, F14.) Al Globus,
Nitin Arora, Ankur Bajoria, Joe Strout, "The Kalpana One Orbital Space Settlement Revised", AIAA
paper, 2007 (from the file name; no date printed)
(http://alglobus.net/NASAwork/papers/2007KalpanaOne.pdf; the https address fails its certificate),
read 2026-12-15. Some lines were already quoted in the slag research, C13.
- On earlier designs: "Lewis One kept the rotating habitat a few meters from non-rotating shielding.
  Contact between these is a catastrophic failure mode not addressed by any of the studies."
- "Rotating the shielding requires a stronger hull than earlier designs, but avoids catastrophic
  failure modes when a rotating habitat contacts non-rotating shielding only a few meters away."
- Docking: "The protruding end caps are a lightweight material to redirect sunlight into the
  settlement and are not used for day-to-day living, only docking operations."
- Radiators spin with it: "thermal radiators attached around the rotation axis of the settlement in
  the middle"; "A disk with 560m radius outward from the hull appears adequate".
- Pointing: "Kalpana One's axis of rotation is aligned with the solar system's north-south axis to
  provide continuous natural light through transparent end caps." The radius is "the minimum
  necessary to provide 1g at the hull when rotating at no more than 2rpm."

**F23. All-rotating vehicle: despin to dock; docking at the hub under spin is "probably not a good
option".** Joosten, JSC-63743, February 2007 (F16's source), pp. 21-23, read 2026-12-15.
- "during assembly, refit, and resupply operations, the vehicle would be despun and access to the
  habitat module could be made via a zero-g docking port."
- "The simplest would be to despin the vehicle every time the crew must egress or ingress, but this
  may be quite involved, as the entire vehicle must be "safed" for micro-g operations, and
  propellant will be expended for each cycle."
- "Docking a lander to the AG vehicle under rotation is probably not a good option, as even a
  docking at the hub would destabilize the rotational motion."
- "Docking loads, plume impingement forces, maximum maneuvering requirements, etc. may be more
  significant structural design drivers than the loads identified during AG operations."

**F24. Hempsell (2019): even a despun port moves with the spinning section's imbalance.** M.
Hempsell, "Docking with Rotating Space Systems", *Journal of the British Interplanetary Society*
72:153-160 (2019), **abstract only**, from the BIS shop page
(https://bis-space.com/shop/product/docking-with-rotating-space-systems/), read 2026-12-15.
- "System concepts incorporating artificial gravity typically place these ports in a despun
  section."
- "the inevitable misalignment between the intended and actual mass properties of the spinning
  section will create a motion of the docking port that is outside the design misalignment range of
  the standard docking systems."
- Remedies named: active mass-property control, or moving the port so it "remains fixed in space";
  "A simplistic assessment suggests that the trade-off ... would seem to favour motion control on a
  mass and complexity basis."
- This was the only study found that addresses despun-port docking directly. No study comparing
  docking on the spin axis against a despun port side by side was found (negative).

**F25. Docking with a rotating target: Orion's requirement is 0.4 deg/s.** E. Bruce Jackson et al.,
*Investigation of Control System and Display Variations on Spacecraft Handling Qualities for
Docking with Stationary and Rotating Targets*, NASA/TM-2010-216194, NASA Langley, February 2010
(https://ntrs.nasa.gov/citations/20100008933), read 2026-12-15.
- "the Orion Systems Requirement Document [8] requires the CEV to be able to dock with a spacecraft
  rotating up to 0.4 deg/s."
- "The investigation also showed high workload and handling quality problems when manual dockings
  were performed with a rotating target."
- Derived: Drum 1 turns at 11.34 deg/s, 28 times that requirement.

**F26. O'Neill (1974): transfer at the rim at matched speed.** O'Neill 1974 (F15's source).
- "engineless vehicles can unlock from the outer surface of one cylinder at a preset time, move in
  free flight with the tangential velocity (180 meters per sec or 400 miles per hour) and lock on to
  the other cylinder at zero relative velocity."

### E. Rings without a static section (question 5)

**F27. NASA's all-rotating Mars vehicle: about 5% more mass and no despun joints.** Joosten,
JSC-63743, February 2007 (F16's source), read 2026-12-15.
- Foreword: "Results from this study produced a unique approach to vehicle steering and attitude
  control without massive, despun vehicle components or excessive propellant consumption. Very
  little (~5%) additional structural or propellant mass was identified".
- Why earlier designs split into rotating and static parts: "Large mechanical rotation joints are
  required with continuous 100 kilowatt- to megawatt-level power transmission across the
  interfaces. While such mechanisms are undoubtedly technically feasible, the mass, complexity and
  reliability of such devices may prove challenging."
- Steering by precession: "torquing the rotating vehicle at right angles to the desired steering
  direction. This torque would need to be applied intermittently during the proper phase of the
  vehicle rotation." Control-jet steering for a whole mission "could exceed 15 tons (assuming 1440
  degrees of total turning)" (the degree sign written out).
- Pointed equipment without a despun platform: star-tracker images computationally "despun"; "some
  form of phased-array antenna, or switchable fixed beam antennae" hoped for downlink.
- Issues left open: "crew ingress/egress and transfer options, designs for external pointed devices
  such as antennae and star trackers".
- Also all-rotating: Kalpana One (F22). Partly static: the Stanford torus (F20, F21) and Nautilus-X
  (F18, F28), whose docking port and propulsion sit on the non-rotating core.
- Gateway Foundation / Orbital Assembly "Voyager Station": no primary design document was found or
  read; what it does for docking, radiators and pointing is **not sourced** (negative). Space.com's
  article refused the request (HTTP 403).

### F. Detachable or modular rotating habitats (question 6)

**F28. Nautilus-X: a centrifuge that attaches to the ISS through an airlock and can separate.**
Holderman 2011 (F13's source), read 2026-12-15. A concept; never built.
- "Existing Orbiter External Airlock used to attach Centrifuge to ISS", which "Also provides a
  contingency AirLock capability".
- "Centrifuge can also serve as independent Emergency Shelter node", with "Independent internal
  separation capability from ISS for major contingency situation".
- "Drive motor(s) will be in ISS/Orbiter External Airlock"; "Ring Flywheel can be either driven from
  ex-Orbiter External Airlock or be self-contained on Hub [requires Hub battery-bank]".
- Demonstrator size: "30ft OD with 50in. cross-section ID"; its table gives 0.18 g at 6 rpm and 0.51
  g at 10 rpm for 30 ft diameter.

**F29. Gemini XI (1966): a flown spinning pair of spacecraft, released afterwards.** NASA, "Sept.
14, 1966, Gemini XI Artificial Gravity Experiment", image feature, page dated 14 September 2016
(https://www.nasa.gov/image-feature/sept-14-1966-gemini-xi-artificial-gravity-experiment), read
2026-12-15.
- "By firing their side thrusters to slowly rotate the combined spacecraft" the crew "were able to
  use centrifugal force to generate about 0.00015 g of artificial gravity."
- "The tether was released following two orbits of the artificial gravity experiment".

**F30. SICSA RING: tethered modules that retract and dock.** Sasakawa International Center for
Space Architecture, University of Houston, "RING: Rotationally INduced Gravity Vehicle with
elliptical pressurized modules", draft brochure, undated (its references reach 2004), a student
design study (https://sicsa.egr.uh.edu/sites/sicsa/files/files/publications/ring-brochure-draft.pdf),
read 2026-12-15.
- "The radius of RING, measured from its center to its outer modules, is 100 meters. With rotational
  speed of 1.63 rpm, RING achieves a centrifugal force of 0.3 g."
- "The three-body system is connected by tethers that retract to enable direct docking between
  modules." "The system is designed to retract once every two months for resupply and maintenance."

**F31. A NASA patent: modules circling a non-rotating station.** NASA Technology Transfer,
"Spacecraft with Artificial Gravity Modules", NASA Ames Research Center, US Patent 11,884,425, page
undated (https://technology.nasa.gov/patent/TOP2-311), read 2026-12-15.
- Modules "generate artificial gravity by traveling along a circular path around the non-rotating
  space station."
- The problem it names: "the need to mass balance the entire rotating spacecraft in order to
  eliminate or minimize rotational imbalance"; the page also cites the difficulty of docking other
  craft to rotating stations (paraphrase).
- Related, SP-413 Chapter 7 (https://settlement.nss.org/75SummerStudy/Chapt7.html), read 2026-12-15:
  "it may be possible to develop bearings (possibly magnetic) with so little drag that a structural
  shell could be left stationary while a relatively thin vessel containing an atmosphere rotates
  inside it. Such a bearing cannot be built now".

**F32. Negative finding: no study of a populated drum that undocks from its carrier ship.**
Searches of NTRS and the web ("detachable centrifuge module", "separable artificial gravity
module", "modular rotating space station", rotating habitat detaching from a carrier) found no
published study or NASA concept in which a settlement-scale rotating habitat separates from a
static carrier to fly as its own vessel, or is towed. What exists: the separable small centrifuge
(F28), a flown spun-and-released pair (F29), retracting tethered modules (F30), and growth by
building more whole habitats or growing one incrementally. SP-413 lists for the torus "the
possibility of incremental construction" (Chapter 4), and estimates growth "assuming 3 yr for the
duplication of a habitat by a workforce equivalent to 12 percent of a habitat's population"
(Chapter 7). Kalpana One "is intended to be replicated many times, and expanded" (F22).

### G. Spin-up and spin-down (question 7)

**F33. O'Neill (1974): motors against the partner cylinder, three years, 3% of the power.**
O'Neill 1974 (F15's source).
- "To accelerate the cylinders up to the required rotational speed, static torque is transmitted
  through the compression framework that joins the two cylinders of a pair. For a spin-up time of
  three years, a constant 560,000 horsepower is needed; this is 3% of the generator capacity of a
  cylinder."
- "After spinup, the same motors can provide maintenance power for frictional losses and for
  attitude control about the spin axis."
- Derived: 560,000 hp is about 418 MW.

**F34. SP-413: the shield as reaction mass (already sourced, slag research C12).** Chapter 5,
re-read 2026-12-15: "If the shield is used as a reaction mass during spin-up of the torus it would
counter-rotate at approximately 0.07 rpm; the relative velocity between the shield and the torus,
would thus be about 100 m/s. The torus is prevented from scraping against the shield by a positive
positioning device."

**F35. Thrusters: about two days to 4 rpm for a 210,000 t m2 vehicle; a kick motor for Nautilus-X.**
- Joosten 2007 (F16's source), p. 8: "A thrust level of ~10 N would be adequate to establish a 4 rpm
  rotation rate in around two days, utilizing 100 kWe arcjets (assuming 30% jet efficiency)." Its
  Table 1 assumes "Moment arm = 50 m" and "Vehicle Ixx =2.1x108 kg-m2"; propellant for spin-up (or
  down) from 580 kg at 310 s to 180 kg at 1,000 s specific impulse.
- Holderman 2011 (F13's source): "Kick motor utilized as both primary start-up and spin maintenance
  mechanism"; the drawing labels "Start-up Thrusters".
- Derived, for scale: spinning up costs about 1.22 MJ per tonne at Drum 1's rim (kinetic energy
  only, no losses).

## Sources that could not be reached or were not read

- thyssenkrupp "The world's largest bearing" story (18 m, per search summaries): 404.
- Space.com article on Voyager Station: HTTP 403. Huisman's own slew-bearing page: not found.
- Clément and Bukley, *Artificial Gravity* (Springer, 2007): not read.
- Hempsell 2019 (F24): only the abstract.
- Galileo spin bearing paper (F13): only the NTRS abstract.
- Likins 1967 dual-spin criteria: still not read (paywalled); NASA TR R-362 (F19) read instead in
  part.
