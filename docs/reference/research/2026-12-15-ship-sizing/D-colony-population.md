# R4: How many people one colony module needs (genetics, skills, growth)

Research scout notes, read 2026-12-15. Sourced facts only, no design. Builds on
`docs/reference/research/2026-11-13-mothership-sizes/README.md` section 10 and helper file I
(Frankham, Bradshaw and Brook 2014, Ne >= 1000; Frankham 1995, wildlife Ne/N 0.10 to 0.11;
Traill et al. 2007, median MVP 4,169; Marin and Beluffi 2018, 98). Those are not repeated here.

Markers: "derived" = my own arithmetic. "search summary only" = seen only in a web-search
summary, not on the page. "page reader" = words relayed by a page summariser, not the page text.
Everything else was read from the page or PDF text itself (downloaded and converted to text).

## Short answer

- **Genetics.** Published crew estimates run from 98 (Marin and Beluffi, strict managed pairing,
  no catastrophe) and 150 to 180 (Moore, kin-based crew, 6 to 8 generations) up to 14,000 to
  44,000 (Smith 2014, five generations, at least one severe catastrophe, built to keep 100% of
  the founders' genetic variation). Smith calls 40,000 "safe and well-considered" and, in a later
  comment, 18,000 "ideal" and about 10,000 the realistic genetic minimum (F1, F2). The one
  measured human Ne/N found is 0.60 to 0.66 (autosomal, Polar Eskimo genealogy), and that paper
  says humans generally run 0.3 to 0.9 (F6). With Frankham's Ne >= 1000 that gives a census of
  about 1,500 to 3,300 (derived, F7). Smith's own numbers imply Ne/N 0.585 (derived).
- **Real founder populations survive but pay a price.** Tristan da Cunha: 28 founders, 36% of
  islanders asthmatic (F8). Hutterites: fewer than 90 ancestors, more than 40,000 descendants,
  more than 28 recessive diseases, carrier rates up to 1 in 6.5 (F9). Pitcairn: of 12 founding
  women only 6 left genes in today's descendants (F10). A fast-growing colony keeps the small
  founders' effective size (F6).
- **Gene bank.** Recommended in words (Marin 2017: "even a tiny crew could carry enough genetic
  material to entirely prevent inbreeding"), but no source found puts a number on how far it
  lowers the needed population (F5, F11). Smith did not model it (F2).
- **Skills and industry.** Salotti's 110 is a survival minimum that assumes "all activities for
  survival are possible without computers and robots" and only iron, glass, ceramics, clothes,
  duricrete and solar-cell industry (F12 to F14). A modern economy has 867 detailed occupations
  (US SOC 2018, F21). Small isolated populations lose technology (Kline and Boyd 2010, including
  the Polar Inuit losing kayaks after a plague, F19). Naroll's ~500 is cited as the size where
  specialist roles appear (F22). O'Neill put an economic space colony above 10,000 (via Metzger,
  F15). No published estimate was found of the population needed to run a full modern industrial
  economy with no trade; the Mars "one million" traces to a SpaceX plan, not an economic analysis
  (F17). Metzger argues robots, not people, close the industrial loop (F15, F16).
- **Growth.** Highest documented human rate: Hutterites, natural increase 41.5 per thousand in
  1950, a doubling about every 17 years (derived, F23). The United States 1790 to 1860, with
  immigration, grew about 3.0% a year, doubling about every 23 years (derived, F25); Malthus
  quoted 25 years. Pitcairn grew about 2.6% a year despite losing most of its men (derived, F26).
  A table of fill times is in F27.

## How this was read (robots.txt, checked 2026-12-15)

Allowed (no ClaudeBot, Claude-User or anthropic-ai group, wildcard allows the path) and read:
pmc.ncbi.nlm.nih.gov (`/articles/` allowed), arxiv.org (`/abs`, `/pdf`), www.cambridge.org
(`/core/product/` allowed; `/core/services/aop-*` PDFs disallowed and not used), stafforini.com,
www.centauri-dreams.org, www.space.com, archive.news.ufl.edu, www.census.gov, www.gutenberg.org,
digitalcommons.wayne.edu, www.smithsonianmag.com, iifiir.org, ntrs.nasa.gov. www.bls.gov: curl got
"Access Denied" for robots.txt; the page reader reported no Claude group and a wildcard that does
not cover `/soc/` (page reader), so the SOC user guide PDF was read.

Skipped, and why:
- www.nature.com: `User-Agent: ClaudeBot` and `anthropic-ai` `Disallow: /`. Salotti 2020 read from
  its PMC copy instead.
- europepmc.org and link.springer.com: ClaudeBot and anthropic-ai `Disallow: /`.
- ui.adsabs.harvard.edu: ClaudeBot and anthropic-ai `Disallow: /`.
- www.academia.edu (Smith's own upload of the 2014 paper): Claude-User has its own group, but
  ClaudeBot falls to `User-agent: *` `Disallow: /`. Skipped.
- phys.org: ClaudeBot disallowed from `/news/`.
- hal.science / hal.archives-ouvertes.fr, pubmed.ncbi.nlm.nih.gov, journals.sagepub.com (New
  Space, Musk 2017 and Cannon and Britt 2019): bot-check or Cloudflare challenge pages. Not
  bypassed.
- www.sciencedirect.com: HTTP 403. www.eurekalert.org: robots.txt 403. spacex.com 2017
  transcript PDF: HTTP 404.

---

## 1. Genetics

### F1. Smith 2014: 14,000 to 44,000, safe figure 40,000, with a catastrophe assumed
- "I review the central issues of population genetics (effects of mutation, migration, selection
  and drift) for human populations on such voyages, specifically referencing a roughly
  5-generation (c. 150-year) voyage"
- "Population genetics theory, calculations and computer modeling determine that a properly
  screened and age- and sex-structured total founding population (Nc) of anywhere from roughly
  14,000 to 44,000 people would be sufficient to survive such journeys in good health. A safe and
  well-considered Nc figure is 40,000, an Interstellar Migrant Population (IMP) composed of an
  Effective Population [Ne] of 23,400 reproductive males and females, the rest being pre- or
  post-reproductive individuals. This number would maintain good health over five generations
  despite (a) increased inbreeding resulting from a relatively small human population, (b)
  depressed genetic diversity due to the founder effect, (c) demographic change through time and
  (d) expectation of at least one severe population catastrophe over the 5-generation voyage."
- Source: Cameron M. Smith, "Estimation of a genetically viable population for multigenerational
  interstellar voyaging: Review and data for project Hyperion", Acta Astronautica 97:16-29, 2014.
  Abstract read from the bibliography copy at https://stafforini.com/works/smith-2014-estimation-of-genetically/
  (Pablo Stafforini's bibliography site, not the publisher). Corroborated word for word for
  sentence (d) by Space.com (Mike Wall, 28 July 2014,
  https://www.space.com/26603-interstellar-starship-colony-population-size.html), which also
  says "Smith assumed an interstellar voyage lasting roughly 150 years", and for the range by Marin
  2017 (F4). Read 2026-12-15.
- Derived: Smith's safe figure implies Ne/N = 23,400 / 40,000 = 0.585.
- Not read: the paper's body, so the catastrophe's size and rate are not known. Smith's own later
  comment (F2) says the model included "the rate and lethality of expectable catastrophes, e.g.
  plagues".

### F2. Smith's own later gloss: 10,000 minimum, 18,000 ideal, 40,000 with a 2x margin; no gene bank modelled
- "I came to 10’s of thousands as genetically healthy populations of vertebrates almost never, in
  the natural world, fall below about 5,000."
- "So, I prefer to use about 10,000, which is closer to reality, genetically, for health in
  animals such as humans."
- "So, my figure of 40k is roughly 2x the actual figure of 18k that I find ideal, for many
  reasons."
- "I don’t entertain ideas like a single female with sperm bank or just sending egg and sperm
  banks"
- Source: comment signed "Cameron M. Smith", 9 May 2014, under Paul Gilster, "Optimal Worldship
  Populations", Centauri Dreams, 8 April 2014,
  https://www.centauri-dreams.org/2014/04/08/optimal-worldship-populations/ . Read 2026-12-15.
  (A blog comment, not the paper; the commenter's identity is not verified.)
- Space.com (same article as F1): "Sending frozen sperm and eggs on the voyage with a limited
  number of human "tenders" is also an option, Smith said, though he didn't consider it seriously
  in the new paper."
- The same Centauri Dreams post (Gilster's text) says: "A ship starting out with a crew of 150
  loses 80 percent of its genetic diversity after thirty generations. Even 500 is too small a
  number" and "Somewhere between 10,000 and 40,000 is where we find a starting population that can
  maintain 100 percent of its original genetic variation."

### F3. Moore 2002: 150 to 180 for six to eight generations
- "A starting population of 150 to 180 would best sustain itself at the same rate over six to
  eight generations, while fitting into the geometric contours of a spacecraft, Moore said. Every
  person would have the opportunity to be married – with a choice of at least 10 possible spouses
  within three years of their age – and to be a parent, he said."
- Also: trips "of 200 years or more to settle remote planets".
- Source: University of Florida News, "UF Researcher: Distant Space Travel Better Conducted As
  Family Affair", February 14, 2002 (ahead of his AAAS talk),
  https://archive.news.ufl.edu/articles/2002/02/uf-researcher-distant-space-travel-better-conducted-as-family-affair.html .
  Read 2026-12-15.

### F4. Moore 2003 (the paper) and how later simulation judged it
- The 2003 paper exists as a book chapter: "J.H. Moore, "Kin-based crews for interstellar
  multi-generational space travel", in Interstellar Travel and Multi-Generation Space Ships, K.
  Yoji, F. Bruhweiler, J. Moore and C. Sheffield (Eds.), ... Collectors Guide Publishing,
  Burlington, Ontario, Canada, pp.80-88, 2003." (Marin 2017's reference 10). The chapter itself is
  not online; not read.
- "Considering a space journey where immigration and emigration are not possible, Moore concluded
  that a 200 year-long mission should have an initial crew of 150 – 180 people."
- "The second is the model presented by Moore (2003), that succeeds to bring settlers to another
  Earth under a 200 year-long flight, but the final crew is largely diminished (about a third of
  the initial crew) and about 20% of them show inbreeding of various levels. The third scenario is
  the model by Smith (2014) that is more successful in maintaining genetic diversity for the same
  journey duration."
- Marin also restates Smith: "an initial crew of 14000 – 44000 members is well-optimized to ensure
  healthy offspring, even in the case of a sudden disaster occurring once during the mission."
- Source: Frédéric Marin, "HERITAGE: A Monte Carlo code to evaluate the viability of interstellar
  travels using a multi-generational crew", Journal of the British Interplanetary Society 70:184-195,
  2017, preprint https://arxiv.org/pdf/1708.08649 . Read 2026-12-15.
- So: the figure is 150 to 180 (both the 2002 release and Marin's reading of the 2003 chapter).
  The "about 160, or 80 with delayed births" in the earlier pass is still unconfirmed.

### F5. Marin 2017 on gene banks and disasters (qualitative)
- "We find that both the Moore and Smith scenario would greatly benefit from coupling a kin-based
  crew together with a cryogenic bank of sperm/eggs/embryos to ensure a genetically healthy first
  generation of settlers."
- "This means that even a tiny crew could carry enough genetic material to entirely prevent
  inbreeding even on long timescales, and would avoid the potential difficulties of creating
  artificial wombs and the problems of a lack of human parents to raise the children [43]."
- "Although IVF is a complex medical procedure which may not be suitable aboard a very small ship,
  fertilization from stored sperm is very much simpler."
- "Contrary to what was predicted, all three scenarios are resistant to a sudden disaster that
  destroys a third of its population."
- Source: as F4. Read 2026-12-15. No number is given for how many people a bank saves.

### F6. Human Ne/N measured from a genealogy: 0.60 to 0.66 (autosomal); humans 0.3 to 0.9
- "the speed of the loss is not determined by its census size N (including individuals of both
  sexes and all ages) but by its effective size Ne"
- "If we use the actual population size at the end of the study period (N=299), the estimate for
  NeA/N was 0.60. Similarly, we obtained NeX/N=0.47, NeMit/N=0.18 and NeY/N=0.13. If we use the
  harmonic mean of the population size during the period as a representative of the actual
  population size (N=271.9), the estimates for NeA/N, NeX/N, NeMit/N and NeY/N were 0.66, 0.51,
  0.20 and 0.15, respectively."
- "Humans generally exhibit higher values (0.3–0.9) than other animals (Frankham 1995)."
- A warning that matters for a fast-growing colony: "In a population varying in size, the
  long-term effective size is close to a harmonic mean of the sizes during the period. Therefore,
  if a population experienced a bottleneck or a rapid expansion from a small population, the
  effective size could be quite small in relation to the current census size."
- Population: Polar Eskimos of North Greenland, 1850 to 1940; "The population size in the early
  nineteenth century was estimated to be approximately 150 or less."
- Source: Shuichi Matsumura and Peter Forster, "Generation time and effective population size in
  Polar Eskimos", Proceedings of the Royal Society B 275(1642):1501-1508, 2008,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC2602656/ . Read 2026-12-15.
- Note: N here counts all ages (not adults only as in Frankham 1995), and this is an unmanaged
  population. No Ne/N for a human population under planned pairing was found.

### F7. What those ratios give for Frankham's Ne >= 1000 (derived)
- N = Ne / (Ne/N): at 0.66, about 1,500; at 0.60, about 1,700; at 0.585 (Smith), about 1,700;
  at 0.3 (low end of the human range), about 3,300. All derived.
- The mitochondrial and Y ratios (0.13 to 0.20) are far lower; those lines are lost faster.

### F8. Tristan da Cunha: 28 founders, 36% asthma
- "The population derives from just 28 founders."
- "Settlement of Tristan da Cunha occurred beginning in 1817 with soldiers who remained behind
  when a British garrison was withdrawn from the island, followed by the survivors of several
  shipwrecks. In 1827, five women from St Helena, one with children, emigrated to Tristan da Cunha
  and married island men."
- "There were 96 individuals diagnosed as asthmatic (36%), and heritability estimates were similar
  to those from nonisolated population samples (multifactorial threshold model, h2 = 48%)."
- "at the time of the fieldwork for this study, the population of the Island of Tristan da Cunha
  was 299 individuals"; "The mean inbreeding coefficient for the asthma cases was .045, and that
  of unaffected individuals .046."
- Source: David L. Duffy, Katherine A. Siminovitch, Ricardo Zamel, Kenneth R. Chapman, Nicholas G.
  Martin and Noe Zamel, "Variation at DENND1B and Asthma on the Island of Tristan da Cunha", Twin
  Research and Human Genetics 22(5):277-282, published online 14 October 2019, Cambridge University
  Press, https://www.cambridge.org/core/product/3B5F6BEB2DA763AA1120A02AC6E727F1/core-reader .
  Read 2026-12-15.
- The "15 founders" figure sometimes quoted was not supported; this paper says 28. That outbred
  asthma "rarely exceeds 10%" was search summary only.

### F9. Hutterites: fewer than 90 ancestors, more than 28 recessive diseases
- "In 1874, continued religious persecution led 1265 Hutterites to emigrate to the United States
  (Eaton and Mayer 1953) where 443 Hutterites settled into three colonies"; "This population
  originated from approximately 90 founders, resulting in a number of genetic diseases that are
  overrepresented, underrepresented, or unique."; carrier frequencies "found to range from 1/6.5
  to 1/48 in this group (Chong et al. 2012)".
  Source: Barbara Triggs-Raine et al., "Development of a diagnostic DNA chip to screen for 30
  autosomal recessive disorders in the Hutterite population", Molecular Genetics and Genomic
  Medicine 4(3):312-321, 2016, https://pmc.ncbi.nlm.nih.gov/articles/PMC4867565/ . Read 2026-12-15.
- "Detailed genealogical records that extend back to the early 1700s during their tenure in Russia
  trace the >40,000 extant members of this founder population to fewer than 90 ancestors."
  "To date, >28 AR diseases have been observed in members of this population"; "The combined
  carrier frequency for cystic fibrosis (c.1521_1523delCTT + c.3302T>A) is 0.093 (1 in 11)."
  Source: Jessica X. Chong et al., "A Population-Based Study of Autosomal-Recessive Disease-Causing
  Mutations in a Founder Population", American Journal of Human Genetics 91(4):608-620, 2012,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC3484657/ . Read 2026-12-15.

### F10. Pitcairn and Norfolk Island: 33 adults sailed, 17 founders' genes survive
- "Christian along with 8 other mutineers, 6 Tahitian men and 18 Tahitian women (plus a baby girl)
  fled to the Pitcairn Islands"; "Conflict became rife, with numerous murders as well as suicide,
  leaving all Tahitian men and 7 mutineers dead."; "On the 8th June 1856, a total of 193
  inhabitants of Pitcairn Island were relocated."
  Source: Miles C. Benton et al., "'Mutiny on the Bounty': the genetic history of Norfolk Island
  reveals extreme gender-biased admixture", Investigative Genetics 6:11, 2015,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC4558825/ . Read 2026-12-15.
- "There were 9 male founders (Bounty mutineers of Caucasian ancestry) and 12 female founders
  (Polynesian ancestry)."; "In total, 11 male founders and 6 female founders contribute genes to
  present-day individuals"; "on average one-third of the genomes of present-day islanders (single
  large pedigree individuals) is derived from 17 initial founders."; "Founder effect (inbreeding
  and marker-derived homozygosity) significantly influenced height."
  Source: Stuart Macgregor et al., "Legacy of mutiny on the Bounty: founder effect and admixture on
  Norfolk Island", European Journal of Human Genetics 18(1):67-72, 2009 (issue January 2010),
  https://pmc.ncbi.nlm.nih.gov/articles/PMC2987173/ . Read 2026-12-15.

### F11. Frozen gene banks: no number found
- Ballou 1992, the classic conservation paper on the question, gives in its abstract record only:
  "Through cryopreservation, an adequate level of genetic diversity can be maintained, mainly in
  several species in which populations are small." Source: record of J.D. Ballou, "Potential
  contribution of cryopreserved germ plasm to the preservation of genetic diversity and
  conservation of endangered species in captivity", Cryobiology 29(1), February 1992, International
  Institute of Refrigeration FRIDOC,
  https://iifiir.org/en/fridoc/potential-contribution-of-cryopreserved-germ-plasm-to-the-preservation-94284 .
  Read 2026-12-15. No figure.
- Harnal et al. 2002 (Cryobiology 44:122-131, simulations of banking strategies) found "Wild Bank"
  plus sperm use five times a year worked best: search summary only (PubMed showed a browser
  check). Nothing on population size.
- Smith did not model banks (F2); Marin says a bank could "entirely prevent inbreeding" but gives
  no saving in people (F5). Negative finding stands.

## 2. Skills and industry

### F12. Salotti 2020: 110, from working time versus time available
- "It is based on the comparison between the time requirements to implement all kinds of human
  activities for long term survival and the available time of the settlers. An important parameter
  of the model is called the sharing factor, which allows some reduction of time requirements per
  individual if, for example, the activity concerns the construction of an object that can be
  shared by several individuals."
- "The minimum number of settlers has been calculated and the result is 110 individuals."
- "This is obviously a rough estimate with numerous assumptions and uncertainties."
- "110 individuals could thus be insufficient for survival on the Moon but a more detailed study is
  needed before drawing any conclusion."
- Source: Jean-Marc Salotti, "Minimum Number of Settlers for Survival on Another Planet",
  Scientific Reports 10:9700, 16 June 2020, doi:10.1038/s41598-020-66740-0, PMC copy
  https://pmc.ncbi.nlm.nih.gov/articles/PMC7297723/ . Read 2026-12-15.

### F13. What Salotti's 110 assumes about industry
- "It is nevertheless assumed here that such challenges can be faced and that all activities for
  survival are possible without computers and robots."
- "Though rather limited, several important industries will have to be implemented to produce iron
  based objects (including simple vehicles), clothes (there must exist a way to make a space suit
  from available local resources), glass, ceramics, duricrete (concrete like material) and
  photovoltaic cells."
- "There will be no LED for artificial lighting, there will be no complex chemistry for hydroponic
  cultures and water will be filtered without artificial systems."
- "For the sake of simplicity, it is assumed here that the initial amount of resources and tools
  sent from Earth will be rather limited and as a consequence will not have much impact on
  survival."
- "All in all, the annual working time capacity is estimated at 31.25% of the annual living time."
  ("About one fourth of the population is assumed unproductive.")
- "for 110 persons, half of the working time requirement is in the domain of social activities,
  including raising babies, health care and cultural events."
- On reaching a modern society: "Then for each new base, efforts can be concentrated on the
  development of new industries in order to achieve a modern society step by step, after centuries
  of development."
- Genetics is outside his model: he cites Marin and Beluffi's "greater than 98" and says "the
  problem has not been addressed in terms of engineering capacities and human resources".
- Source: as F12. Read 2026-12-15.

### F14. Salotti's sharing factors (the values)
- "whatever the activity, the sharing factor is equal to 1 for 1 individual and then increases
  with the number of individuals according to a curve that follows, as a first approximation and
  in most cases, a logarithmic law (in a way similar to productivity gains)."
- Oxygen: "For 100 individuals, the sharing factor is estimated at 25. For oxygen production and n
  individuals, a good estimate is thus provided by n0.7." (n to the power 0.7.)
- Construction: "For 10 individuals, the total working time would therefore be divided by a sharing
  factor of 2. Now, in order to divide the working time by another factor of 2, the number of
  individuals might have to exceed 100. In this case, n0.3would be a good approximation of the
  sharing factor."
- Child raising: "it is assumed that the sharing factor slowly increases towards 8, which would be
  an asymptotic maximum."
- Splitting into groups: "Imagine for instance that the settlement is split into groups of a
  hundred individuals with autonomous life support and energy systems. In this case, the sharing
  factor of activities linked to life support or energy would resemble a step function"
- Source: as F12. Read 2026-12-15.

### F15. Metzger et al. 2013: robots close the loop; O'Neill's 10,000; electronics is the hard part
- "Gerard K. O’Neill (1989) estimated in the 1980’s that an orbiting space colony could become
  economic only if it had a human population of greater than 10,000 to perform manufacturing
  tasks."
- "In their analyses, O’Neill and Zubrin did not include the effects of robotic laborers in lieu of
  humans to lower the costs"
- "Closure is the ability to replicate all aspects of the system in space so that nothing further
  is required from Earth to build replicas. Nearly full closure is vastly easier to achieve than
  full closure (Freitas and Gilbreath 1980), because the manufacture of electronics and computer
  chips requires heavy, high-tech equipment"
- "So the objective is for the first robotic “colonists” on the Moon to fabricate a set of, say,
  1700’sera machines and then to advance them steadily through the equivalent of the 1800’s,
  1900’s, and finally back into the 2000’s."
- Source: Philip T. Metzger, Anthony Muscatello, Robert P. Mueller and James Mantovani,
  "Affordable, rapid bootstrapping of space industry and solar system civilization", Journal of
  Aerospace Engineering 26(1):18-29, 2013 (NASA Kennedy Space Center authors), preprint
  https://arxiv.org/pdf/1612.03238 . Read 2026-12-15. (O'Neill's 10,000 is Metzger's citation of
  O'Neill 1989; O'Neill not read.)

### F16. Metzger: the numbers of the robot route
- "This indicates that bootstrapping can be achieved with as little as 12 metric tons (MT) landed on
  the Moon during a period of about 20 years."
- "The mass of industrial assets at the end of bootstrapping will be 156 MT with 60 humanoid
  robots, or as high as 40,000 MT with as many as 100,000 humanoid robots if faster manufacturing is
  supported by launching a total of 41 MT to the Moon."
- Also: "the assessment in this paper is very rough and is intended mainly to organize our thinking
  on this topic". Source: as F15. Read 2026-12-15.

### F17. Mars "one million": a plan figure, not an economic analysis
- "A sustainable, self-sufficient population of one million people can be achieved on Mars within
  100 years, according to a new modeling study published by Kevin Cannon and Daniel Britt, both at
  the University of Central Florida. Their study drew on a plan sketched out by Elon Musk of
  SpaceX, which begins with about 12 people landing on Mars, followed by multiple ships carrying
  100 to 200 passengers at every launch opportunity, roughly every 26 months."
- "Only food is not obtainable from raw materials on Mars."
- Source: "A Million People on Mars May Not Be Wishful Thinking", Air & Space / Smithsonian
  magazine, November 5, 2019,
  https://www.smithsonianmag.com/air-space-magazine/million-people-mars-may-not-be-wishful-thinking-180973468/ .
  Read 2026-12-15. A magazine report, not the paper. Cannon and Britt (New Space, 2019,
  doi:10.1089/space.2019.0018) model food for a million; they do not derive the million.
- Musk's New Space 2017 paper ("Making Humans a Multi-Planetary Species") puts "at least a million"
  as the size of a self-sustaining city: search summary only (SAGE showed a Cloudflare challenge;
  the SpaceX transcript URL returned 404).
- That Zubrin expects "industrial independence will require millions of people": search summary
  only, of a secondary book; not used.

### F18. Arguello et al. 2023: 22, but a psychology model that assumes Earth resupply
- "Beyond mining a few basic minerals and water, the colonizers will be dependent on Earth resupply
  and replenishment of necessities via technological means"
- "From our multiple simulations and scenarios (up to 28 Earth years), we found that an initial
  population of 22 was the minimum required to maintain a viable colony size over the long run."
- Source: Edgar Arguello, Sam Carter, Cristina Grieg, Michael Hammer, Chris Prather, Clark Petri,
  Anamaria Berea, "An Exploration of Mars Colonization with Agent-Based Modeling", arXiv:2308.05916,
  submitted 11 Aug 2023 (preprint), https://arxiv.org/abs/2308.05916 . Read 2026-12-15. Not a
  self-sufficiency figure.

### F19. Small isolated populations lose technology (Kline and Boyd 2010)
- "Recent models of this process predict that large, well-connected populations will have more
  diverse and complex tool kits than small, isolated populations."
- "Here, we show that in Oceania, around the time of early European contact, islands with small
  populations had less complicated marine foraging technology."
- "In a linear regression model, the effect of population size on the number of tools is strong
  and highly significant (β = 0.805, p = 0.005)."
- "the Tasmanian tool kit gradually became simpler after isolation from mainland Australia" and
  "the isolated Polar Inuit lost kayaks, the leister and the bow and arrow when all knowledgeable
  people died during a plague, only to have these skills reintroduced by long-distance migrants
  from Baffin Island"
- Source: Michelle A. Kline and Robert Boyd, "Population size predicts technological complexity in
  Oceania", Proceedings of the Royal Society B 277(1693):2559-2564, 2010,
  https://pmc.ncbi.nlm.nih.gov/articles/PMC2894932/ . Read 2026-12-15. Sample: 10 island societies.
- Link (my observation): the Polar Inuit are the same population as F6, about 150 to 300 people.

### F20. Division of labour is limited by the size of the market (Adam Smith 1776)
- Book I, Chapter III is titled "THAT THE DIVISION OF LABOUR IS LIMITED BY THE EXTENT OF THE
  MARKET." and opens: "As it is the power of exchanging that gives occasion to the division of
  labour, so the extent of this division must always be limited by the extent of that power, or,
  in other words, by the extent of the market. When the market is very small, no person can have
  any encouragement to dedicate himself entirely to one employment"
- Source: Adam Smith, An Inquiry into the Nature and Causes of the Wealth of Nations (1776),
  Project Gutenberg eBook #3300, https://www.gutenberg.org/cache/epub/3300/pg3300.txt . Read
  2026-12-15.

### F21. How many occupations a modern economy has: 867 (US SOC 2018)
- "As in the 2000 and 2010 SOC, the 2018 SOC contains 23 major groups which are broken into minor
  groups. In the 2018 SOC there are 98 minor groups. Each minor group is broken into broad
  occupations, of which there are 459. There are, at the highest level of specification, 867
  detailed occupations."
- "The SOC covers all jobs in the national economy, including occupations in the public, private,
  and military sectors."
- Source: U.S. Bureau of Labor Statistics, "2018 Standard Occupational Classification User Guide",
  November 2017 (update April 15, 2020), https://www.bls.gov/soc/2018/soc_2018_user_guide.pdf .
  Read 2026-12-15 (PDF text extracted locally).
- "The SOC classifies all occupations in which work is performed for pay or profit." So unpaid
  work (child raising at home) is outside the 867.

### F22. ~500 for specialist roles (Naroll), and Hutterite colonies split at about 167
- "Naroll (1956) concluded, from an analysis of maximum village size in 30 small scale societies,
  that there is a critical threshold at ~ 500 individuals beyond which social cohesion depends on
  having a top-down authoritarian organisational structure, associated with the emergence of
  specialist social, political and economic roles."
- "Fig. 2a plots the size at fission for 97 fission events that occurred in the two Hutterite leuts
  over a 90-year period. In this case, the distribution is approximately normal, with mean size at
  fission of 166.5 ± 25.8SD"; "Means sizes of the two daughter communities after fission are 76.0
  ± 12.7SD and 91.2 ± 17.1SD".
- Kibbutzim: "These data suggest a minimum size at foundation of 150."
- Source: Robin I.M. Dunbar and Richard Sosis, "Optimising human community sizes", Evolution and
  Human Behavior 39(1):106-111, 2018, https://pmc.ncbi.nlm.nih.gov/articles/PMC5756541/ . Read
  2026-12-15. (Naroll 1956 is cited, not read.) A 14.3-year average between Hutterite fissions was
  search summary only and not found in the page text.

## 3. How fast a colony grows

### F23. Hutterites: natural increase 41.5 per thousand (1950), 35.5 (1971)
- "the Hutterite crude birth rate declined from 45.9 per thousand in 1950 to 38.4 per thousand in
  1971"; "The Hutterite rate of natural increase declined from 41.5 per thousand in 1950 to about
  35.5 per thousand in 1971."
- Source: L.M. Laing, "Declining Fertility in a Religious Isolate: The Hutterite Population of
  Alberta, Canada, 1951-1971", Human Biology 52 (1980), abstract,
  https://digitalcommons.wayne.edu/humbiol/vol52/iss2/13 . Read 2026-12-15.
- Triggs-Raine 2016 (F9): "the Hutterites have been one of the most rapidly growing populations in
  the world".
- Derived: doubling time = ln 2 / r: 41.5 per thousand gives about 17 years; 35.5 gives about 19.5.

### F24. Hutterites over 138 years (derived)
- 443 colony settlers in 1874 (F9, Triggs-Raine) to ">40,000 extant members" (F9, Chong 2012):
  a factor of at least 90 in 138 years, an average of at least 3.3% a year, doubling about every
  21 years. Derived. (">40,000" is a lower bound; the 2012 count date is approximate.)

### F25. United States 1790 to 1860, and Malthus's 25 years
- US resident population 3,929,214 (Census Day August 2, 1790) and 31,443,321 (June 1, 1860), with
  "35.6" percent increase 1850 to 1860. Source: U.S. Census Bureau, "Decennial Census of Population
  and Housing by Decades", https://www.census.gov/programs-surveys/decennial-census/decade.1790.html
  and https://www.census.gov/programs-surveys/decennial-census/decade.1860.html . Read 2026-12-15.
- Derived: a factor of 8.0 in 70 years, 3.0% a year, doubling every 23 years. This includes
  immigration and new territory, so it overstates natural increase.
- "In the United States of America, where the means of subsistence have been more ample, the
  manners of the people more pure, and consequently the checks to early marriages fewer, than in
  any of the modern states of Europe, the population has been found to double itself in
  twenty-five years." Source: T.R. Malthus, An Essay on the Principle of Population (London, J.
  Johnson, 1798), Project Gutenberg eBook #4239,
  https://www.gutenberg.org/cache/epub/4239/pg4239.txt . Read 2026-12-15. Derived: 25-year doubling
  is about 2.8% a year.

### F26. Pitcairn 1790 to 1856 (derived)
- 33 adults plus a baby in 1790 (F10) to 193 in 1856 (F10): a factor of about 5.7 in 66 years,
  about 2.6% a year, doubling about every 26 years, despite the killings that left one adult man by
  1800. Derived. Refshauge and Walsh 1981 ("Pitcairn Island - fertility and population-growth,
  1790–1856", Annals of Human Biology) is the primary study; not read.

### F27. Fill-time table (all derived)
Years to grow by a factor F at annual natural increase r: years = ln F / r.

| r (example) | doubling | x2 | x5 | x10 |
|---|---|---|---|---|
| 4.15% (Hutterites 1950) | 17 | 17 | 39 | 55 |
| 3.0% (US 1790-1860, with immigration) | 23 | 23 | 54 | 77 |
| 2.6% (Pitcairn 1790-1856) | 27 | 27 | 62 | 89 |
| 2.0% | 35 | 35 | 80 | 115 |
| 1.0% | 69 | 69 | 161 | 230 |

The 4.15% case needed fertility near the human maximum (crude birth rate 45.9 per thousand, F23).
F6 warns that growth from a small start leaves the effective size near the founders' harmonic mean.

## Negative findings (searched, not found)

1. Smith 2014's body text (catastrophe size and rate, the Ne/N he used beyond the abstract's
   23,400 of 40,000): ScienceDirect 403; academia.edu and ADS disallow ClaudeBot. Only the abstract
   was read.
2. Moore 2003 chapter text: not online. Moore's "about 160, or 80 with delayed births" (New
   Scientist via Wikipedia in the earlier pass) remains unconfirmed; the two readable sources say
   150 to 180.
3. Ne/N for a human population under managed pairing: none found. The only measured human value
   read is an unmanaged Arctic population (F6).
4. A number for how much a frozen gene bank lowers the population needed: none, in Ballou 1992's
   record, Marin 2017 or Smith (F5, F11). Harnal 2002's abstract could not be read (PubMed check).
5. A published estimate of the population needed to sustain a full modern industrial economy with
   no trade: none found. Salotti (110) is pre-modern survival; Metzger substitutes robots; the Mars
   million is a launch plan (F13, F15, F17). The earlier repo question "on the order of a million"
   has no analytical source behind it in what was readable.
6. A NASA "10^4 to 10^5 transition to self-sufficiency" figure appeared in a search summary; its
   source could not be identified or read. Not used. (Curreri's NASA paper, ntrs 20070018800, was
   read and argues instead for a family-sized "homestead" unit of 2 to 10 people; it does not treat
   genetics or skills.)
7. Tristan da Cunha retinitis pigmentosa and other island disorders: not searched further.
8. Hutterite fission interval (14.3 years): search summary only.
