# The band's roof: vaults, domes, one tube, opaque, or vaults with the shield at the ends (2026-12-18)

Why this exists: the operator, 2026-12-18, looking at the 1,000,000-home band's glass roof in the
game: "Why the arched roofs at all? Is that how we'd probably do it?" A challenger agent compared
the roof forms against the plan in
[the master plan, section 3.21](../../../design/mothership-master-plan.md) and its research in
[the ship sizing scan](../2026-12-15-ship-sizing/README.md). Read only; nothing in the plan or the
generator was changed by this note. The scripts beside it are the agent's own arithmetic (run with
`node <file>.js`).

Checked by the orchestrator the same day: the vault radius (88.8 m) and pull (9.0 MN/m), the dome
radius over a 142.8 m block at the same rise (159.6 m, 1.80 times the vault's), the spinning disc's
centre tension from a 10 t/m2 shield (314 MN/m), the floor (455 km2), the roof's water (5.27 Gt)
against the discs' (3.79 Gt), and the drum's shielded area (833 km2) all came out the same.

## The verdict: keep the vaults, move the shield

- **The ribbed glass vault is the right way to hold the air.** A circular arch is the exact shape
  for a uniform pressure, so the ribs work in pure tension, as NASA SP-413's glass on ribs did.
- **The mistake is loading the vault with the 10 t/m2 water shield.** Put the shield on two
  unpressurised discs, one over each open end of the band. The roof then becomes clear glass, is
  always in tension, and weighs far less.

Why the roof need not be shielded, by the plan's own reasoning (3.21.4): the roof needs a shield
only against rays that come through the open ends. A ray that crosses the far side of the ring has
already met that side's hull shield. Discs over the ends stop every ray that would escape that way,
so the roof needs no shield at all. With the plan's ray model plus a disc plane (derived): discs
spinning with the ring leak nothing; still discs 50 m off the band's edge let through 0.3% of the
radiation reaching the floor, 10 m off 0.01 to 0.06%; a 500 m hole for the hub 0.1 to 0.3%.

## What the plan has wrong or understates

- **"Water nearly cancels the air" holds only on average across the span.** In normal service the
  net load per m2 of floor runs from 3.8 kPa toward the axis at the crown to 62.5 kPa toward the
  floor at the gutters (derived from the plan's 97.5 kPa and 53.5 degrees), so a circular rib bends
  all the time. After an air leak each rib becomes a compression arch carrying the water: pinned
  arch buckling, q = (pi^2/alpha^2 - 1) EI/R^3 (Timoshenko and Gere 1961, Art. 7.5, not opened:
  check it), needs EI of about 41 GN m2 per rib at a safety factor of 3, about 0.1 to 0.2 t of
  carbon per m2 of floor against 13 kg for ribs sized for tension only.
- **The roof's mass is understated.** `data/ship/gen_rules.ron` judges it at 0.3 t per m2 of floor,
  leaving out the buckling-sized ribs and the gutter beams (14.5 MN/m over 21 m spans, a bending
  moment of about 530 MN m). With water on the roof, 0.4 to 0.6 t is likelier.
- **One sentence in 3.21.3 says the opposite of what is built.** "The vaults run along the ring,
  9.3 km each": the 9.3 km vaults run along the axis, across the band, and span around the ring,
  which is what `crates/humanity-ship/src/ship_gen/parts.rs` builds.
- **The sizing script's random numbers lose precision** (seed times 1103515245 passes 2^53). Rerun
  with `Math.random` it gives 53/56/64% and 51/54/65%, within 2 points of the plan: harmless.
- Everything else tested checks out: 9.0 MN/m, 18.1 MN, 200/11 kg, 31,000/3,646/34,621 t-force,
  1.16, 55 m, 43.3/78.4 kPa, 255/43 kPa.

## The comparison (per ring, derived unless marked)

| Option | Rib pull | Supports | Shield, and the hull's hoop load | Load flips if the air is lost | View | Roof mass, t per m2 of floor |
|---|---|---|---|---|---|---|
| (a) 142.8 m vaults with water (the plan) | 9.0 MN/m | 152,000 columns at 31,000 t-force | 5.3 Gt on the roof; 255 kPa | yes, arch buckling | blue, cell walls limit it | about 12 |
| (b) cushions 142.8 by 48 m, ties where paths cross | 16.2 MN/m in total at the same 36 m rise | 66,000 ties at 70,800 t plus 870 MN valley cables | the same | yes | the same | about 12 |
| (c) one tube | 472 MN/m (the plan's row) | the edges | 1.57 m2 of skin per m2 of floor | no | about 3 km of air | about 16 |
| (d) opaque roof, lamps | any | any | on the roof or in discs | only if on the roof | none | about 0.05 plus the shield |
| (e) (a) in clear glass, the shield in end discs | 9.0 MN/m | 152,000 columns, always in tension | 3.8 Gt in the discs; about 142 kPa | no (the roof weighs about 3 kPa) | clear, true colour; the ends dark | about 0.3 (plus 8.3 in the discs) |

- **(b) is a trade, not an improvement.** With glass between ribs, the total rib material is pR
  either way (pR/2 in each of two directions; Roylance): halving the stress helps only a uniform
  skin, and panes between ribs are not one. At the same rise, a sphere through the corners of a
  142.8 m square has a 160 m radius, so 1.8 times the rib material. (a) already keeps columns off
  homes. ETFE cannot be the skin: 1 atm is 340 to 400 times its 250 to 300 Pa (Architen). The pane
  grid, and so the seal length, is unchanged.
- **(c) is ruled out.** A full tube 9.3 km across cannot fit inside a 7.77 km radius, and a half
  tube holds about 3 km of air on average, throwing away the roof's 57-fold air saving.
- **(d) is what habitat studies do once light comes from lamps.** Kalpana One: "an opaque strong
  material ... should be used for most of the hull"; Lewis One abandoned natural light; SP-413's
  chevrons pass light but give no view. The plan already grows crops under lamps and says the glass
  is for the view. It wins on seals: one bonded skin instead of 1.32 million km of pane joints per
  layer. It beats (e) only if the view of the far side is given up.
- **(e) is the drum's shielding without the drum's air.** It shields 833 km2, as the drum does,
  instead of the band's 989 km2. Spinning discs carry their own spin load in tension, 314 MN/m at
  the centre (the standard rotating disc solution), about 0.25 m of carbon tapering toward the rim,
  roughly 73 Mt for the pair. The ring stays stable in spin (1.32, the plan's own flat-cap case).
  The cost: the discs hide cold space from the roof, so the roof can no longer be the radiator
  (3.21.6); the discs' outer faces can take that job.

**Seals, failures and upkeep.** Every glazed option uses the same 0.5 by 2 m panes: 2.9 m of joint
per m2 of floor per pressure layer, 1.32 million km per ring. On top of that (a) has a skin facing
vacuum over the water, where a leak boils shield water away; cells 10 m deep whose walls narrow the
view to 11 degrees either side of straight up at a 2 m cell spacing; and a roof that, with the air
gone, still carries 10 t/m2 of water in compression. In (e) a broken pane falls back on its twin,
and a hole in a disc loses no air.

## What to build, and the operator's choice

Build (e): keep the vault geometry, ribs, mullions and gutter rails exactly as planned, so the
generator's vault code does not change; make the glass clear; add an end-disc shield beside
`Shield::OnRing`. The one choice that is the operator's: dark discs at the ends instead of open
space. The plan already describes "the dark through the open ends", so the look barely changes.
If the water must stay on the roof, shorten the span to 48 m over the ring paths (a row already in
the plan's own table): 3.0 MN/m, 1/27 of the buckling stiffness and 38 m of air on average, at the
cost of columns in the streets the homes face.

Status: put to the operator 2026-12-18; his answer goes here and into 3.21.

## Sources

- [NASA SP-413, chapter 5](https://nss.org/settlement/nasa/75SummerStudy/Chapt5.html) and
  [appendix K, chevron shields](https://nss.org/settlement/nasa/75SummerStudy/5appendK.html)
- [Globus et al., Kalpana One Revised (2007)](https://settlement.nss.org/alglobus/_alglobus.net/NASAwork/papers/2007KalpanaOne.pdf)
- [Roylance, Pressure Vessels, MIT](https://web.mit.edu/course/3/3.11/www/modules/pv.pdf)
- [Dempster, Biosphere 2 engineering](https://ecotechnics.edu/?p=174)
- [Eden Project architecture](https://www.edenproject.com/about-us/architecture)
- [Architen ETFE guide](https://www.architen.com/wp-content/uploads/2022/01/Architen-ETFE-System-Guide-to-Design-3.pdf)
- Timoshenko and Gere, Theory of Elastic Stability (1961), not opened.
