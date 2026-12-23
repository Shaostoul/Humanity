# What counts as a harmful flash or pattern on a screen: effects, films on a wall, film grain, stripes

**Researched 2026-12-23** (Pacific). Both documents below were read that day.

**This is a reading of public standards by an AI working on the project. It is not medical or legal advice, and
nobody who wrote it is a doctor or a lawyer.** The standards say themselves that they lower the risk of a seizure
and cannot take it away.

## The question

The game lets at most three flashes a second onto the screen (`docs/design/visual-effects.md`, section 4). What
exactly do the standards count as a flash, how is a film counted, does film grain count, and do still patterns?

## Short answer

- **A flash** is a change of a tenth of white or more and back again, when the darker of the two is under 80% of
  white. Up to three in any second are allowed. A saturated red counts by its colour, however dark it is.
- **A film** is counted by the share of its picture that flashes together: more than a quarter of it. Fast cuts count
  as flashes when they make parts of the screen flash.
- **Film grain does not count,** as long as it is fine and balanced: spots smaller than 0.1 degree. Ours are one dot
  of the screen, about 0.026 degree.
- **Still stripes can be harmful too,** which we had not looked at: more than five clear light and dark pairs over more
  than 40% of the screen, with the same difference in brightness as a flash.

Both documents are copyrighted. What they say is told here in our own words, with the place to read it; the one
phrase in quotation marks is exact.

## Findings

### The web's standard: WCAG 2.2

Source: Web Content Accessibility Guidelines 2.2, W3C Recommendation of 12 December 2024,
<https://www.w3.org/TR/WCAG22/#dfn-general-flash-and-red-flash-thresholds> (the glossary's entry on the thresholds).

- **W1. A general flash** is a pair of opposing changes in relative luminance of 10% or more of the most there can be,
  where the darker image is below 0.80. A change is counted from one peak or valley to the next (note 2).
- **W2. A red flash** is a pair of opposing changes to or from a saturated red. Red is saturated when it is 80% or more
  of red, green and blue together, and the two states must differ by more than 0.2 on the CIE 1976 u'v' diagram
  (note 3). This wording is new in 2.2.
- **W3. It passes** with no more than three of each kind in any second, or when all that flashes together covers no more
  than a quarter of any 10 degrees of what somebody sees. The example is a box of 341 by 256 dots on a screen of 1024 by
  768 (note 1).
- **W4. Fine patterns are left out.** Flashing that is a fine and balanced pattern, "such as white noise or an
  alternating checkerboard pattern", with squares smaller than 0.1 degree at the usual distance, does not break the
  limits. The entry gives no other condition.
- **W5. Everything on the page counts together.** The explanation of success criterion 2.3.1 (updated 17 September 2025,
  <https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html>) adds up the areas that flash at the
  same time. It does not mention grain or noise in a video.

### The broadcasters' standard: ITU-R BT.1702-3

Source: Recommendation ITU-R BT.1702-3, November 2023, <https://www.itu.int/rec/R-REC-BT.1702-3-202311-I/en> (its PDF).

- **B1. A flash** (annex 1, guideline 1) is a pair of opposing changes of 20 cd/m² or more with the darker image below
  160 cd/m². An ordinary (SDR) picture is taken to have its white at 200 cd/m² (note 3), so these are the same 10% and 80%
  as in WCAG. A brighter dark side has a rule of its own, for HDR only. A change to or from saturated red counts at any
  brightness.
- **B2. A sequence is not allowed** when more than 25% of the displayed screen flashes together, and there are more
  than three flashes, which is six changes, in any second. Flashes whose starts are 334 ms or more apart are accepted
  on a 60 Hz screen, and 360 ms or more on a 50 Hz one.
- **B3. Fast cuts** are held to the same limits when they make areas of the screen flash.
- **B4. More than five seconds** of flashing may be a risk even inside the limits. This is said as a calculation, not as
  a rule.
- **B5. Regular patterns** (guideline 2, and attachment 1, which some administrations use): possibly harmful with more
  than five clearly visible pairs of light and dark stripes, in any direction, straight or curved, or made of rows of
  spots. It takes more than 40% of the screen when they stand still, and more than 25% when they turn, sway, flash or
  change places. The difference in brightness is that of a flash (B1). Stripes that flow smoothly one way are left out.
- **B6. A filter in the player** is named as a way to protect people (annex 4): a softer change from picture to picture,
  between 10 and 30 changes a second.

## Still unknown

- Whether a film's grain, being coarser than one dot after it is stretched over a wall, stays under 0.1 degree. It is
  weak, far under a tenth of white over a whole field, so it does not reach B1. Measuring a grainy clip would settle it.
- How B5 is meant for a drawing whose strokes point many ways. The text speaks of regular patterns and gives no measure
  of regular. An analysis program made for broadcasters would settle it; they cost money.

## Sources that could not be read

- Ofcom's guidance on flashing images: its website refused automated reading (error 403 at an address that was guessed).
  It was wanted for the British wording on cuts and on patterns.

## What it means for this project

**Certain:**

- The flash count of `src/renderer/effect_player_tests.rs` uses W1's numbers.
- The grain of the looks (`assets/shaders/effect_look.wgsl`) is one dot, and as often lighter as darker. On a
  65-inch television at 2560 dots across and 1.2 m away a dot is 0.026 degree, and about the same on a 24-inch monitor
  at 60 cm. W4 leaves it out.
- The "Old screen" look draws a dark line every 4 dots over the whole picture, 35% darker, and "Sketch" and "Blueprint"
  draw strokes 5 and 7 dots apart. In bright or evenly shaded pictures that is more than five pairs, over more than 40%,
  with more than the difference of B1. (As read that day. The same day's change holds both under it: patches of strokes
  that point different ways, and lines that take at most 7% of white away.)

**Our judgement:**

- Treat B5 as a limit for the looks, though it is written for television and only some administrations use it: strokes in
  small patches of at most five pairs that point different ways, and lines that lose at most 8% of white.
- Count a film by the picture's own quarter (B2), whatever its size on the screen. That is stricter than W3 for a
  screen far away, and looser for one that fills the view, where a quarter of 10 degrees is less than a quarter of the
  picture.
- Films get one flash a second, not three, because the effects of the game share the same screen (W5).

Not medical or legal advice.
