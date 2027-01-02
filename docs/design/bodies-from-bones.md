# Bodies from bones and muscles

How a person's body is made to look like a person, and the plan for making any creature the same way.
Written 2026-12-24. Rungs 0 (in part), 1, the suit, the first layers, hair's first rung and single hairs up close are built;
the rest is planned.

**Code:** `crates/humanity-core/src/body_recipe.rs` (the recipe file), `crates/humanity-animation/src/muscles.rs`
(how the skin moves), `crates/humanity-animation/src/look.rs` (`LookLibrary::skin`, `build_person`),
`src/engine/animation.rs` (`skin_material`, `detail_blocks`), `src/gui/pages/showroom.rs` (`draw_details`,
`draw_wearables`), `scripts/gen-makehuman-skins.js`, `scripts/lib/skin-texture.js`; the suit: `scripts/gen-suit.js`,
`scripts/lib/suit-shape.js`, `scripts/lib/suit-picture.js`; the layers: `crates/humanity-core/src/worn_layers.rs` (the
file), `crates/humanity-animation/src/layers.rs` (the shapes), `CharacterLibrary::plates_for`; the hair:
`crates/humanity-core/src/hair_recipe.rs` (the file), `crates/humanity-animation/src/hair.rs` (how it grows),
`scripts/gen-hair-sheet.js` (the picture of strands).
**Data:** `data/characters/recipes/person.ron`, `data/characters/skins.ron`, `data/characters/characters.ron`
(`dress`), `assets/models/characters/makehuman/skins/`, `data/characters/suit.ron`, `assets/models/characters/suit/`,
`data/characters/layers.ron`, `data/characters/dyes.ron`, `data/characters/hair.ron`, `assets/models/characters/hair/`.
**Around it:** [character-animation.md](character-animation.md) (the bodies, how they move, sections 14 and 16),
[surface-finishes.md](surface-finishes.md) (how skin, cloth and eyes take light).

## What the operator asked (2026-12-24, his words)

"Oh, we could add NPCs to pictures to show not empty rooms. We can even pose people in silly fashions. Also, our weakest
3D model right now is the player model. Can we somehow recreate humans in a Spore game like fashion where we use the bones
layout the body and the the muscles and stuff are procedurally generated. Muscles could be made bigger or smaller on a
slider in game. Other body features as well. I imagine a lot of the structure is just vertex and uhm... nurbs/vectors and
lines? If we do this right it can make creating infinite unique creatures really easy and cheap."

## The idea

One recipe describes any body: BONES (points joined by lines), MUSCLES (a rounded shape along a line between two places on
the bones), and a SKIN over them. The recipe is a text file. Sliders and seeds change its numbers. The game turns it into
triangles once, when it changes, and from then on draws and moves it like every other body.

Two skins over one recipe:

1. **Creatures: the skin is made from the recipe** (rung 3). The bones' and muscles' shapes are blended into one smooth
   surface, cut into triangles, and each point takes its bones from the shapes that made it. This is what Spore did
   (Chris Hecker, "My Liner Notes for Spore"). His warnings to design for: big spine pieces give rough weights, and fat
   bodies shear at the torso.
2. **People: a real human skin, moved by the muscles under it.** A face, hands and feet made of blended round shapes look
   like clay, and everybody notices a wrong human. So a person keeps the MakeHuman surface.

**NURBS, vectors and lines (his question).** Bones are lines, and a muscle is a rounded shape along a line. Neither needs
NURBS: graphics cards draw triangles, and a smooth surface from blended shapes joins limbs without seams, which NURBS
patches do badly. Lines stay in the recipe, where they are cheap to keep and to send.

## The body people have, and how it is swapped (written 2027-01-01)

Checked against the code 2027-01-01: `scripts/body/` (`README.md`, `fit.js`, `moves.js`), `scripts/gen-makehuman-body.js` (`PEOPLE`),
`scripts/gen-makehuman-look.js`, `scripts/gen-makehuman-skins.js`, `scripts/lib/thin-sheet.js`.

The operator, 2026-12-31: "The body definitely needs work or we need to find a better one." On 2027-01-01, with three bodies side by side
in the game: "Let's go with MHR and plan for an upgrade if need be."

**What a body is.** MakeHuman's 19,158 numbered points, and for the figure people have one movement for each of them
(`scripts/body/moves/<name>-<female|male>.bin`, 115 KB). Everything else hangs on the numbers, not on the places: clothes, hair, the
joints, sliders, the skin's pictures. So another figure needs no change in the game's code and none in the clothes' data.

**Now: `mhr`.** Meta's Momentum Human Rig, at the build nearest to ours. It lies close to MakeHuman's own shape (5 to 6 mm from it on the
average), with a smoother chest and waist. Chest, waist and hips: the woman (1.59 m) 79, 61 and 93 cm; the man (1.73 m) 92, 72 and 96.

**The next candidate: `blender`.** The two realistic bodies of Blender Studio's Human Base Meshes (CC0), fitted and kept as the same kind
of list. 88, 63 and 94 cm; 110, 82 and 96. What it does better: her chest is rounder and her waist clearer, both have fuller thighs and
calves, and his chest, arms and legs show their muscles. It lies 12 mm (her) and 20 mm (him) from MakeHuman's shape: a sportier person.

**The bare form** (2027-01-01; the operator: "I really just want to make sure the base model is good because them everything off of that can
look good"). Edit look, Body, "Show the bare form": the figure as a sculptor's study, in one matt clay colour (`clay` in
`data/characters/characters.ron`) under the page's lamps, with nothing on and no hair, standing, walking or sitting.
Only an adult is shown so; on anybody else the switch changes nothing. It is never saved, is no part of the
look and nobody else sees it. Code: `Study` in `src/gui/pages/showroom/figures.rs`, `clay` in `DressChoice`.

**Every figure is smooth,** with no private part in any of them, as a shop's mannequin is: MakeHuman's own had a small point at the tip of her
chest, 2 to 4 mm out, and the makers' bodies folds or mounds between the legs, 4 to 14 mm. Both places are laid anew as a thin sheet held by
the body round them (`scripts/lib/thin-sheet.js`), in every body and in every slider, so none brings them back and no two together. At the
neck the WAY from MakeHuman's body to the figure is laid so: it ended too soon there, and stood round the neck as a folded collar, seen for
the first time in clay. `the_bare_form_is_smooth` reads the chest and the front.

**Hands, feet, wrists and arms are as large as people's** (2027-01-01). Held against 1,986 women and 4,082 men of the US Army's survey of 2012
at the same height, her feet were 11 % too short, her ankles 15 % and both wrists 13 % too thin, his hands 7 % too long and his upper arms
25 % too thin. A little of MakeHuman's own shapes mends it (`scripts/body/limbs.json`): hands and feet are within 1 %, wrists and ankles
within 6 %. Girths of flesh stay below the survey's, because our people are slim and soldiers tensed their arms for the tape. Only the
figure people have takes them; the two others of Edit look are their makers' own. `node scripts/body/measure.js` reads it again.

**A woman's face and a man's, and the chest in its place** (2027-01-01). Held against the same survey her face was as wide as his, where a
woman's is 6 % narrower, both had their eyes 6 to 7 % too close together, and her chest was fullest 3 cm too high, which made it look shallow.
The same file mends it: cheekbones and eyes are within 2 %, the head's length and breadth within 3, the face's length within 5, her chest's height within 1 cm.
Noses and lips stay as they were: they differ between people more than between women and men, and have their own sliders. The smoothing of the
chest's tip is narrower since (2.4 cm round it, before 3.4): it had taken 2 cm off the far end of the chest's size. The tape lies over the
chest's own tip now (`sizes.ron`), which stays within 1.6 cm of the fullest height on all three figures and at every size.

**Bones and muscles under the skin** (2027-01-01; seen in drawings of the clay form, not in the game yet). MHR's figure comes from a few numbers:
right as a whole, and smooth as a tube wherever a bone or a muscle should show. Blender's was sculpted by hand and has them. What is narrower than
5 cm across there and missing on ours goes onto ours, 2 to 3 mm of it in most places and never more than 5: shoulder blades, the furrow of the
spine, ribs, belly, navel, kneecaps, shins, calves, the neck's tendons (`scripts/body/relief.js`). Chest, lap and seat are left out. Our own points
carry it, so clothes, sliders and bones go on fitting. What is narrower still, collarbones and the cords of the neck, the finer skin makes
("Bones and cords under the skin" below).

**The man, halfway to the sculpted one** (2027-01-02; seen in drawings of the clay form, not in the game yet). Beside Blender's figure ours was
flat at the chest, the shoulders and the seat; the operator was asked whether he may go halfway towards it, and said yes. `scripts/body/toward.js` takes his
flesh there and leaves his bones: a plain mean of the two would have lowered his hips by 2 cm and with them how he walks. So each point of the sculpted
figure is first brought to where our joints are, by the bones it hangs on, and ours goes half the way to it. His joints stay where they were to half a
millimetre; only the shoulders go out, by 6 mm each, and take their arms with them. Head, hands and feet keep their form, and so does the skin between the
legs and the one point low on the back that the skeleton's root hangs on (5 mm there put a foot into the stairs). Round the chest 101 cm (before 92), the
waist 77 (72), the hips 99 (96); from his volume about 69 kg at 1.73 m (63). His limbs are within 8 % of the survey's men. How far he goes is one number,
`toward` in `scripts/body/fit.js`; the woman stays as she was.

**To swap the body:**
1. A new source: a reader for it in `scripts/body/sources.js` and a row in `fit.js`; then `node scripts/body/fit.js <name>`. Its licence
   first: a dated finding (`docs/reference/findings/`), for a slider's far end as much as for the body itself, and its words in `SHAPE`
   (`scripts/body/moves.js`), which the makers write into the files and their source notes. MHR's are Apache 2.0, not CC0
   (`docs/reference/findings/2027-01-01-mhr-body-licence.md`): its two texts stay beside the files, and go when MHR goes.
2. `node scripts/gen-makehuman-body.js --body <name> --out DIR` makes its game files without touching ours: look at them in a sandbox
   beside today's, in swimwear at the least. Look before choosing.
3. `PEOPLE` in `scripts/gen-makehuman-body.js`, then make again, in this order: `gen-makehuman-body.js`, `gen-makehuman-look.js` (the
   chest past MakeHuman's largest is worked out on the figure), `gen-suit.js`, `gen-makehuman-skins.js` (the plain part of a skin ends at
   places on the figure; 128 MB, so once, at the end). The other makers' `--check` says whether they change.
4. Measure again: the limbs (`scripts/body/measure.js`; what is off is mended in `limbs.json`), the sizes (`data/characters/sizes.ron`: what the tape reads, and a chest's far end), the chest's tip without and with
   its sliders (`thin-sheet.js` lays both plain), folds and thin triangles
   (`fit.js` prints them), cloth off the skin (the tests of `src/engine/animation_look_tests.rs`), the largest person's room.
5. Hair and hats sit on the head, gloves and boots on hands and feet: these stay ours in every figure, so they need nothing.

**All of them in the game, to compare** (2027-01-01). The operator: "Is there some way we could switch bodies on the fly to see how they look
compared to each other in-game?" Under Body, Edit look has a button for each figure: MakeHuman's own, the one people have, and every other one there
is a list for. A press shows it at once, same face, hair, clothes, pose and light; N (`compare_bodies`) goes back and forth between the last two. It
only looks: "Keep this body" is a second press. Each is one slider more for each body, in a group of its own (`figure` in `details.ron`), whose far
end is that figure: the way there from the one people have, worked out by `otherFigures` in `scripts/gen-makehuman-look.js`, 180 KB each. So a new list
in `scripts/body/moves/` has its button after `node scripts/gen-makehuman-look.js --sliders` (7 seconds), two words (`characters.detail_figure_<name>`
and its hint) and its name in `grown_ups` (`sizes.ron`): adults only. Clothes, hair and bones follow, for they hang on the same points, but the clothes
were laid on the figure people have and may sit a little less well. The page: `src/gui/pages/showroom/figures.rs`. It stays, as a tool for judging.

**Sliders to the other body.** Muscle, weight and proportions do not reach it: from MHR's woman to Blender's the points lie 12 mm apart on
the average and the best setting still leaves 12; for the man 19 and 17. What does is five sliders of our own whose far end IS the other
body: the way from one list to the other, cut into shoulders and chest, waist and belly, hips and seat, legs, and arms, each fading into
the next, adding up to the whole. Needed: the five movements for each body in `makehuman_details.bin` (about 200 KB) and five rows in
`details.ron` for the one body each belongs to (`bodies`, as the chest's rows have it); adults only; words by key. Clothes and bones
follow by themselves. Not built; the whole way at once is (the buttons above).

## Photographed skin (rung 0, built 2026-12-24)

Until now a person's skin was one flat colour, so a face had no lips, freckles, stubble or lines.

- **The pictures** are twelve of MakeHuman's photographic skins (CC0): young, middle-aged and old, on the female and the
  male body, one light and one dark. `scripts/gen-makehuman-skins.js` packs each like a garment's texture: the colour in
  the left half, the relief (worked out from the fine shade: pores and lines lie deeper) in the right, BC7, every level.
- **The colour stays the person's own choice.** The picture is divided by its own middle colour and multiplied by the
  chosen one, so the middle of the face is exactly the colour picked, and the lips, lids and lines keep their difference
  from it. Light or dark is taken by itself, whichever is nearer to the colour.
- **Lips on a brown skin** came out pale as chalk at first (seen 2026-12-25 on made-up faces in all ten tones): the dark
  pictures are up to three times darker than the brown tones that wear them, and everything lighter than the cheek was
  multiplied up with it; lids turned orange the same way. The converter now draws a dark picture's lighter parts nearer
  its middle, and its darker parts nearer the middle's hue (`evenLights`).
- **Only what shows is a photograph.** From the collarbones to the knees the picture is one plain colour: the clothes are
  over it. That colour is the face's. The photographed arms and lower legs beside it are brought to it as a whole
  (`matchLimbs` in `scripts/lib/skin-texture.js`, 2027-01-01): on the light pictures the shins have as little as 0.57 of the
  face's green, on the dark ones a man's arms are 1.7 times as light, so swimwear showed dark knees under plain thighs.
- **The body shines less than the face** (2027-01-01, `body` in `data/materials/surface_finishes.ron`): a fifth of the face's oil, and a little
  duller. With the face's oil all over, people in swimwear looked as if rubbed with oil. It goes over from one to the other down the neck.
- **A look names an age** (`young`, `middle`, `old`), `none` for one plain colour, or nothing for the wearer's default
  (`characters.ron`'s `dress`: players young or middle, others all three). It never names a picture, so a new skin needs
  no new words over the network.
- **A crew is no longer one colour.** Each member without a look of their own has a skin, hair and eye colour from
  `characters.ron`'s `complexions`, from the list of the ancestry that counts most in their shape.
- **No shader changed**, and no new memory pool: a skin is held, loaded and let go as a garment without a mesh. It ships
  at 2048 a half, 10.7 MB each, 128 MB in all. Video memory: 32 MB more at the 1K texture level, 128 MB at 2K.
- **A shaved head** shows the scalp's own stubble. Under hair the scalp keeps the hair's colour, as before.

Limits: from 15 m on (the shared body) skin keeps flat colours; the teeth and tongue are still the simple ones, though
MakeHuman has photographed ones beside the skins. The eyes are our own drawing since 2026-12-25 ([surface finishes](surface-finishes.md)).

## What was missing most (ranked 2026-12-24)

Forty-eight pictures of the people as they were (close, 2 m, 10 m and 17 m; noon, morning, lamplight), judged against real
people. Skin matters most, and its colour more than its detail; then hair, eyes and cloth; muscles come last. In order of
what one notices:

| What was wrong | Where from | Now |
|---|---|---|
| Skin like chalk | Every skin colour in `characters.ron` was lighter than any measured skin: up to L* 84, where a survey of 960 people has European cheeks at 59.6 on the average and 73 at the most | Colours from that survey |
| The street seen through collars, sleeves and hems | Skin and suit were left out under clothes right up to the opening | Both are drawn for 4 cm inside every opening (where one piece of clothing ends over another, as a shirt over trousers, is none), 3 to 15 mm under the cloth: the see-through area falls from 3 to 50 square centimetres an outfit to about 1 to 9 |
| A flat bald patch in the crown of the hair | The painted hair of a head without any stands 6 mm off the scalp, through most hairstyles | Under worn hair it lies on the scalp |
| Blond hair in dark and pale blotches (the braid most; 2027-01-01) | MakeHuman's pictures are of dark hair with the shine painted in, up to four times as light as the rest, and the light they are divided by was the mean of the whole picture, its black ground included: the braid came out half as light again as the colour chosen, an afro a third darker | Less than half of the painted light and dark is drawn (`HAIR_PAINTED`), and the mean is taken where hair is drawn (`hairLuma` in `scripts/lib/garment-texture.js`) |
| Bright torn triangles beside the nose and under the eyes | The contact shadow of `near_shade.wgsl` was left out on every triangle turned just away from the light | A flat turned a little past the light now asks what stands over it as its neighbours do; it only fades out 15 to 27 degrees past (2026-12-25; a first try faded it in as the surface turned to the light, and at noon the triangles were still there) |
| White patches of sock on the ankles of jeans and leggings | A sock runs up inside the leg within 5 mm of the cloth, and nothing said which lies on top | Shoes lie under the clothes as the suit does: left out inside the leg, 3 to 15 mm under the cloth for the last 4 cm. Of 107 to 133 square centimetres of sock and shoe outside the women's trousers 2 to 11 are left, at the hem where the shoe's collar meets it |
| Patches of jeans on a lab coat's thigh in every stride, khakis through a woman's T-shirt (2027-01-01) | Trousers were drawn whole under whatever was worn over them, and the two bend differently. A jumper's hem, folded in, was taken for closed because it looks at the trousers | Trousers lie under a top as shoes lie under trousers: left out deep inside it, drawn and laid deeper near its hem (`TROUSERS_UNDER` in `look.rs`), and a top's own edge is always open. Left: a strip at a coat's hem in a long stride and at any hem in a crouch. `no_trousers_come_through_a_top` |
| The road seen through a woman at the groin, in the striped blouse with no trousers (2027-01-01) | An outfit says which skin it hides, skirt and all, and its top worn alone hid by that list wherever its own cloth was near | Half an outfit hides of that list only what its own cloth lies round, not what lies beyond its hem. (Not asking the list at all brought the suit out at the armpits, whose hollow no cloth lies over.) The test asks for the largest single hole of every top worn alone: 11 square centimetres before, 6 at the most now, at hems |
| The space suit out of the armpits of a T-shirt worn with no trousers (2027-01-01, by numbers) | With no trousers the suit is drawn for 12 cm inside every opening, so that one does not look up the hem and out at the neck; a short sleeve ends 8 cm from the armpit | 12 cm at the hem and the collar, 4 at the sleeves: 66 square centimetres in a stride before, under 1 now, 7 beside the front of an open overshirt |
| A skirt torn open at the back | Each half of its vent went with its own leg: 13 to 23 cm open in a stride | Cloth round both legs goes with both of them within 6 cm of the middle (`both_legs` in `look.rs`, worked out when a garment is read, so for modded ones too). The vent stays as made, 2.4 cm |
| A step down the front of a skirt, on somebody standing | Clothes are made on a body with its legs apart. Brought together, they squeezed the skirt's middle. And its front took four fifths of its bones from the hips, which went along when somebody put their weight on one leg: creases up to 94 degrees | Cloth round both legs is stored turned out by as much as standing turns it in (`Hang` in `look.rs`), so it hangs as tailored once the legs are straight down, and its middle goes with the cloth at both its sides (`BothLegs`). What is left, up to 37 degrees in the working drawing, are folds beside the slit at the back |
| Shirt and trousers meet in steps on a body with nothing on (the operator's picture, 2026-12-30) | Each face of MakeHuman's mesh is painted in one colour, so the colours met along whole faces, up and down by 2.3 cm at the waist | An even line is laid through that edge on the mesh as made, and the triangles are cut along it, at the waist and round the neck (`seams.rs`). Only where nothing worn covers that edge (2027-01-01): under a collar it gave skin of the neck the painted shirt's colour |
| Thighs through a skirt on a seat | The same: the front's middle stayed with the hips while the thighs went up, 12 cm through it | The middle goes with its sides: 1.3 cm in the working drawing, not looked at in the game yet |
| Everybody looks cross | MakeHuman's face at rest has its brows drawn down to the nose and the corners of its mouth low | Two sliders rest off their middle (`rest` in `details.ron`, from `REST` in `scripts/gen-makehuman-look.js`): the brows half way up, the mouth's corners a third. The sliders still show 0 there and reach the same ends |
| Spikes of cloth at the armpits | Clothes are made with the arms away from the body; a fighter's stance, elbows out and forward, pressed the cloth between them together | Mostly gone with the relaxed arms people stand with now: a small nick in the fold is left. Smoothing the clothes for that stance was tried and left out (2026-12-25): it takes sharp creases from 720 to 314 on the twelve outfits, held off the body so that nothing comes through, but close up one hardly sees a difference |
| A fighter's stance with fists | The free animation library is made for a fighter | Everybody stands at ease in a way of their own (`standing.ron`; [character-animation.md](character-animation.md) section 19), and the walk's hands are opened (`hands` in `clips.ron`) |
| The darkest skins looked grey, most of all in the shade | Skin is measured with its shine on it, and the game laid another shine over that | The shine is taken out of the measured colour first (`FinishTable::drawn`). On the darkest, red over blue: 1.7 before, 2.6 now, 2.5 measured (worked out, not photographed yet) |
| Faces like masks | Four of the twelve pairs of brows are thin as a pencil line, and a quarter of the people had one of those | The others are what people get; the thin ones are there to choose |
| From 15 m on, blue jeans turned pale grey | One mean colour for a whole outfit, of its whole picture | One above the waist and one below, of the cloth as it is worn |
| From 15 m on, and past the sixteenth person, everybody walked barefoot, their toes in the colour of their shoes | Clothes out there were painted on the shared body | They wear the same clothes as people near, each garment sewn once for the body ([character-animation.md](character-animation.md) section 16, "The shared wardrobe") |
| Eyes without a glint, hair that shines only in sunlight, no pores up close, painted folds | Shading and textures | Next, in this order |

**Real colors to click** (2027-01-01). In the operator's own picture of a face that "seems... off" the cheek read L* 82, a* 2, b* 9; under the same
lamps a figure with a measured skin reads a* 11, b* 14. So the plaster was neither the lamps nor the tone curve: skin is picked from any color there is, and that
one is paler and greyer than anybody's. Beside the free picker Edit look now has a row of tones living people have, for skin, hair and eyes
(`real_colors` in `characters.ron`; the skins are the measured ones below). Nobody's look is changed by itself: a color out of the ordinary may be meant.

**Skin tones.** Every tone is set by measured skin, in L*a*b* (how light, how red, how yellow). The European and Asian ones are
those of Xiao and others (sources below), measured on cheeks. That survey has no African faces, so the African ones come
from the International Skin Spectra Archive (Lu and others, 2025; since 2026-12-25, our own estimates before): 147 African
people measured at Leeds, 4 to 10 places on each. We read its figure 2, whose lines are drawn in the skin's own colour. The
third tone is their average, 40.8 10.3 15.1; the others are how red and yellow those skins are at L* 27, 33 and 46: 7.7 9.0,
8.5 10.7 and 11.7 18.7. The estimates were within three units of them. The four are picked 1 : 1 : 3 : 3 from dark to light, so
that a crowd averages what the 147 do (picked alike they averaged L* 37.7; 2026-12-26). That is a guess at the shape. Still missing: how many people are as dark or as light
as each (the archive's table says, and we have not downloaded it), and anybody measured in Africa itself, which the archive
does not have either. May we use the numbers:
[docs/reference/findings/2026-12-25-measured-skin-tones.md](../reference/findings/2026-12-25-measured-skin-tones.md).

## A person's muscles (rung 1, built 2026-12-24)

- **The recipe** is `data/characters/recipes/person.ron`: thirteen muscle groups, eleven of them with a left and a right.
  Each is one or more strands, written for the left side and mirrored. Its head explains every number, and the game reads
  it again when it is saved.
- **How the skin moves** (`muscles.rs`), worked out once for each body when the library loads:
  - Where MakeHuman's artists made a muscle's shape by hand, the strands only DIVIDE that shape: each point of the skin
    goes to the strands nearest to it, by the fourth power of the distance measured in strand thicknesses. So the front
    and the back of the arm are two sliders, and both at full are the artist's whole arm exactly.
  - Where they made none (the neck, and from the neck to the shoulders), the strands push the skin straight out,
    evened over its neighbours. The clothes' fitting points there move with the skin nearest to them.
  - The neck's and the shoulders' pushes leave the head alone: they had folded the ears.
  - Tried first and dropped: every muscle pushing the skin out from its strands. Shoulders, back and neck came out lumpy.
- **It joins the face and body sliders' movement** before the fold guard, so the guard, the clothes, the normals and the
  feet treat both alike. A muscle moves no bone. A frame costs nothing.
- **The sliders** are the first group under Face and body details on the character page: "Both sides the same" moves the
  left and the right together, and off gives each its own. The eight muscle sliders that moved both sides at once, and
  Belly firmness, are gone from the other groups: the muscles replace them.
- **Over the network** a muscle is one more detail value (`arm_front_left`), so only what was changed is sent, and the
  relay drops an unknown one and clamps the rest (`LookIds`).

## The space suit everybody wears (built 2026-12-24)

The operator: "We'll just have everyone wearing a skin tight spacesuit without a helmet." It is the lowest layer, always on
and under everything else. Nobody is ever drawn barer than in a swimsuit, in no page, picture or test (the one exception: the
smooth, featureless clay study of "The bare form" above, adults only, never saved, seen only by the person themself), and a child is always in
ordinary clothes. (Until 2026-12-29 the rule was: bare nowhere from the neck to the wrists and the ankles. The operator: "We're not
making porn. A swim suit is acceptable attire. If we see the skin and it looks right then we know anything we put on top should
look right too." The swimwear: "Swimwear", below.)

**An anatomy lesson, if one is built later, is a download of its own** (operator, 2027-01-01: "Separate download"). The app holds no
unclothed full figure and no switch for one, and never any such figure of somebody under 18. Why, and how to build it: [the
finding](../reference/findings/2027-01-01-unclothed-figure-and-anatomy-lesson.md). **The bare form is not meant by this:** the clay study for
judging the shape of the body (Edit look, Body, "Show the bare form") is smooth and featureless, in one color, shows adults only, is never
saved, and only the person themself sees it.

- **What it stands for:** a suit that presses with stretch cloth in place of air, which is real research (sources below).
  From the skin out: a soft knit with flat seams; pads where the body curves inward; the squeeze layer, a stretch net with
  lines along which skin does not stretch; a tough open weave. Aboard it rests loose. It is drawn as sportswear: light
  panels on the chest, the back and the outside of the limbs, dark ones where the body bends, seams, and the net's lines.
- **How it is made.** `scripts/gen-suit.js` cuts it from MakeHuman's base mesh (CC0, the mesh both bodies share) at its
  hems (4.5 cm above the wrists, above the ankles, and round the foot of the neck, inside every shirt's collar), 1.8 mm off the skin, so it follows every body, slider and muscle by itself. Cloth spans a hollow instead of
  following it: 398 of its 4,133 points are a fixed blend of the points around them (between the legs, the seat, the chest,
  the navel). The blends are worked out once, by the converter. The chest is smoothed like a sports top's, and the net's
  lines cross between its two sides, never on them.
- **How it is drawn** (`look.rs`, `build_person`): as one more garment in the person's own mesh, 4,820 vertices and 8,028
  triangles, minus what clothes hide. The skin under it is left out, so the two never fight for one place. The skin runs on
  13 mm inside the sleeve and 53 mm inside the leg, so a bent wrist shows no gap.
- **Its colours are the person's own.** Whoever picks a colour for it on the character page (`undersuit` in
  `data/cosmetics/cosmetics.csv`) has that one. Under clothes it is otherwise a calm dark one with a little of the clothes' own
  colour in it (`under` in `data/characters/dyes.ron`, 2026-12-26: safety yellow showed at every collar and sleeve). With
  nothing over it the panels take the colour of the kind's shirt, the legs that of the trousers when they have chosen some. Its picture holds only light and dark.
- **Barefoot, the toes show.** People who wear no shoes have skin on their feet, not painted-on shoes. The hands are bare.
- **It cannot be taken off,** and no choice names it. The wardrobe's None says so. How loose it sits is a slider (Layers, below).
- **Cost:** one texture of 2048, 10.9 MB in the app; about 3 MB of video memory at the 1K level, 11 MB at 2K.
- **Every slider for everybody.** The breasts' size and firmness, and the six body shapes MakeHuman made for one body only,
  are on both bodies. On the male body the size goes from none to full: the small end would dent a chest that has none.

Female and male are starting points: choosing one changes the body under the sliders and keeps their settings. The two bodies
are MakeHuman's own averages, 1.59 m and 1.73 m tall, so no number of ours is in a file. **Not checked:** the two against a
survey of real people (ANSUR II's tables refused our reader). What to look at first when they are: the female body's hip
joints are 189 mm apart for 1.59 m, the male's 217 mm for 1.73 m, so hers are not the wider ones even for her height.

### The helmet (built and looked at in the game 2026-12-28, first step)

The operator: newcomers "should arrive in a sealed spacesuit with a mirror/black visor so no one can see in ... That way they're human
in-game but, they don't have a look yet?" So far it is one more thing to wear on the head ("Suit helmet" in the wardrobe); nobody
wears it by default.

- **Its shape is our own** (`scripts/lib/helmet-shape.js`: a few numbers for the shell, the visor's opening, the ring): a slim shell, a
  visor from ear to ear in a dark frame, a hinge on each side, a metal ring on the shoulders wide enough for a head, a soft joint
  with folds between the two, and a cowl over the suit's hem. `scripts/gen-helmet.js` binds it to MakeHuman's base mesh: the shell to the
  head, the ring to the foot of the neck, the cowl to the body under it, so it follows every body and slider. 16,448 triangles.
- **Nobody can see in, because there is nothing in it.** The visor is no dark glass but a solid black mirror (38% of the light comes back
  head on), and the head, hair, brows and lashes under it are not drawn, near or far (`Garment::closes_the_head`).
- **How each place shines is in its picture:** the right half, a normal map in other clothes, says how much coat a place has, how
  rough that is and how much it throws back (the finish `helmet`, `pictured`, in `data/materials/surface_finishes.ron`).
- **Its colours:** white with a dark frame and a thin orange line; whoever has chosen a colour for the suit has the shell in it too.
- **Cost:** less than the hair it stands in for; a picture of 1024 texels, 2.7 MB.

Next: "no look yet" as a state of its own (the person's own app sends no look until one is chosen), and taking the helmet off by hand.

### Gloves and boots (built 2026-12-28, first step; seen in the game the same day)

They close the suit: `scripts/gen-gloves-boots.js` binds the shapes of `scripts/lib/limb-shape.js` to the base mesh, paints them with the
helmet's paint (`scripts/lib/shell-garment.js`, which the helmet's maker shares) and writes `data/characters/gloves_boots.ron` with two
garments. **The glove's cloth is the hand's own faces**, 1.5 mm off the skin, so every finger stands alone and follows every body; ten hard
white plates lie on it (one on the back of the hand, two on each finger, one on the thumb), each on one bone. **The boot's upper is a
sock of cross-sections**: planes down the shin, a fan of them round the instep, then across the foot, the toes together in one box; on it
a toe cap, a heel cup and an instep plate, and under it a sole of 18 mm that bends where the toes do. Both lock onto the suit with the
collar's metal ring, and a cowl of cloth runs from the ring over the suit's hem. The plates are laid on a smooth surface fitted to what
is under them, so no knuckle or tendon shows through a hard shell.

A glove is a kind of its own (`GarmentKind::Gloves`, the slot "hands"); like a shoe it lies under what is worn over the limb. Whatever is
tagged `suit` has no opening anybody can look into, so no skin is kept at its edges, and takes the suit's colour. `data/cosmetics/sets.csv`
names looks that go on together ("Sealed suit"); the wardrobe lists them first. Nobody wears them by default. Tests:
`no_hand_or_foot_shows_in_the_sealed_suit`, `a_set_goes_on_with_one_press_and_leaves_things_alone`. Seen on both bodies from four sides,
close up, walking (the female body) and by lamplight; eight of them on the square cost about 1 ms a picture, less than eight people in
clothes (2 ms and more). Not tried yet: the wardrobe's one press. Known: on the male body a few specks of the suit show at the helmet's
collar from close by. Next: taking the helmet off by hand, and "no look yet" for newcomers.

**Work gloves and work boots** (made 2026-12-31, drawn outside the game, not seen in it yet) come from the same two shapes and the same
script. `work_boot` is the boot without its ring, its sleeve and its instep plate, with a padded collar round the opening and laces that
cross from eyelet to eyelet; `work_glove` is the glove without its plates. Their paint (`leather`, `leatherAt`) is oiled brown leather
over a black rubber sole, its seams sewn in pale thread, and a grey canvas back with leather on the palm, the thumb, the fingertips and
across the knuckles. They are tagged `work`, so they are no part of the sealed suit. Like every glove and boot they hide all the skin
their file lists, the end of the forearm and the shin inside them too. The sneakers are MakeHuman's white running shoes (`shoes05`).
Every row of the wardrobe has a shape now.

### Hats of our own (made 2026-12-31, drawn outside the game, not seen in it yet)

A cloth cap and a hard hat: `scripts/gen-hats.js`, shapes in `scripts/lib/hat-shape.js`, rows in `data/characters/hats.ron`. Both stand off a
smooth dome, a fit of twelve waves through the head as it is (0.8 mm off it on average), so no ear or brow shows through. The cap has six
panels with sewn seams, eyelets, a button, a band inside and a peak bent like a tile; the hard hat three ribs, a brim all round and the
black band that carries it. They hang on twelve points of the head, so they grow with it every way.

**Hair under them is pressed flat** (tag `crown`, `hair::Crown`): the hat's own points say how low its edge comes at each turn, and over that
edge hair lies at most `hat_mm` (`hair.ron`) off the head, without its curl; past it, it is free again. That goes for hair of ours, for
MakeHuman's ready-made styles and for people far off. The two fedoras have no such tag: hair goes through them as before.

### A backpack (made 2026-12-31, drawn outside the game, not seen in it yet)

A canvas backpack for the `back` slot: `scripts/gen-pack.js`, its shape in `scripts/lib/pack-shape.js`, its row in `data/characters/packs.ron`.
A sack with rounded corners that is fuller below and sags a little, a leather bottom, netting over a soft pad on the side that faces the
back, a lid bound in leather, a pocket, two leather straps drawn taut over lid and pocket with brass buckles, and a loop to carry it by.
5,264 points, 10,328 triangles, one picture of 1024.

- **The shoulder straps** are a string drawn taut round the trunk (a line pulled straight again and again and pushed out of the body each
  time), padded to below the chest and webbing from there to the bottom corner. Each place of a strap hangs on the skin under it, never on
  an arm; the sack goes with the chest as one piece, and the straps' ends with the sack.
- **Laid over what is worn** (kind `Pack`, `look::carry`): points that hang on the same place move in or out together until the lowest of
  them lies 1.5 mm over the cloth, or over the skin where there is none; a place more than 2 cm off is stretched free and only follows its
  neighbours. So it lies as well over a jacket as over a swimsuit. People far off wear it as it is sewn, 13 mm off the skin.
- It holds nothing by itself: what somebody carries is the inventory's. Long hair falls between it and the back.

### Sizes by number (written 2026-12-31, not seen in the app yet)

The sliders of Edit look that stand for a size read it: "67 cm" beside the waist, "28C" beside the chest. Drag the number, or press it and
type one (70, 70 cm, 28 in; 34D, or only D), and the body goes there, as near as the slider reaches.

- **Measured, not looked up** (`crates/humanity-animation/src/sizes.rs`): a plane through the body as the sliders shape it, and the shortest
  way round what it cuts, as a tape pulled tight runs over hollows. Limbs across their bone, the trunk level, lengths from joint to joint.
  The engine measures while the page is open and the look changes (`publish_my_sizes`).
- **Where the tape lies is data** (`data/characters/sizes.ron`): one line for each slider. Under the bust it reads the ribs, whatever hangs over
  them (`without`).
- **The chest's letters** are how much more it reads round the bust than under it, an inch a letter in the US and 2 cm by EN 13402-3 in
  Europe; each way of counting is a row, the first is shown and the next is in the hint. By the engine's own tape the woman's body
  is a 28DD (70A) as made and a 28H (70D) at the first slider's end.
- **Up to an S** ("Breast size, larger still", `breast_larger`; the operator, 2026-12-28): MakeHuman's own movement made longer folds over and
  spreads to the waist, so from its end on the shape is worked out (`scripts/lib/chest-shape.js`): grown skin with a weight in it, at rest on
  the ribs, both sides alike. Typing "28S" moves the first slider to its end and this one on from there. A slider that `hangs` folds on
  purpose, so the fold guard (`unfold_details`) leaves its movement alone and minds only the others. After a new base body it is worked out again.
- **For adults only** (`grown_ups`): who looks younger (`player_look::grown_up`) has no chest sliders on the page, and a look that carries them
  all the same is drawn without them.

### A lab coat (made 2026-12-31, seen in the game 2027-01-01)

White cotton to the middle of the thigh: `scripts/gen-coat.js`, its cut in `scripts/lib/coat-shape.js`, its row in `data/characters/coats.ron`.
6,808 points, 13,108 triangles, one picture of 1024.

- **Trunk and sleeves** are the body's own faces, cut along the neck, the wrists and the waist, let out by 12 to 14 mm and evened 26 times
  over, each time kept off the skin; what lies below the chest and the shoulder blades is no narrower than they are, less a little, as cloth
  that hangs. So shoulders and armpits bend as the body does, with no seam to part.
- **The skirt** hangs from the waist over MakeHuman's own hidden skirt points, which follow every body and have weights of their own: row
  under row the outline a string would take round it, a little wider below, with soft flutes.
- **Sewn on it:** a strip with six buttons, a collar that stands, two pockets and one on the chest with a pen in it, a half belt with two
  buttons behind. Each is held to the coat by one hidden face, so it is one piece of cloth for what moves it (`round_both_legs`).
- It covers the trunk and the arms only, so any trousers go under it; what it is worn with stays as chosen. Loose ones stand further off the
  hips than it was cut for (khakis 26 mm), so by its row's tag `over_trousers` it is laid over them (`over_trousers` in `look.rs`).
- **Each point of its trunk goes with the body some centimetres round it** (`GOES_WITH`), not with the one point under it. Every figure
  sets the base mesh's points a little otherwise, and sewn to them singly the cloth kept a fold under a man's chest and a ring at its tips,
  5 mm off a smooth curve (2027-01-01; now 1.4).

### A wool sweater (made 2026-12-31, seen in the game 2027-01-01)

Cream wool to the hips: `scripts/gen-sweater.js`, its row in `data/characters/knits.ron`. It is the lab coat's cut with other numbers (`CUT`:
how far down, how loose, the collar, and a ribbed band that draws it in at the hem and the cuffs), so the next jumper or cardigan is a file of
numbers and a picture. Its knitting is painted stitch by stitch: plain Vs 6.6 mm wide, three cables down the front, two down the back and one
down each arm, on a ground of small bumps. On top of the shoulders, where the picture is drawn out, the stitches fade.

A **wool hat** goes with it (`wool_hat` in `scripts/lib/hat-shape.js`, made by `scripts/gen-hats.js`): a ribbed brim turned up, six cables and a
ball of wool, its knitting from the same paint (`scripts/lib/knit-paint.js`). With every slider of the head at both ends no place of the head
comes through it. Hair lies flat under it, as under the cap.

### A pleated skirt (made 2026-12-31, seen in the game 2027-01-01)

Checked wool to the knee: `scripts/gen-skirt.js`, its shape `pleated` in `scripts/lib/coat-shape.js`, its row in `data/characters/skirts.ron`. A band
round the waist, and from it 24 folds over the furthest place of hips and thighs, wider toward the hem. The rows below the band hang on MakeHuman's
own hidden skirt, so it goes with every body and both legs, and it swings as loose clothes do. It hides nothing of what is under it, for it is
open below: the suit stays. What is worn above is laid over it
(`over_a_skirt` in `look.rs`, by the row's tag `skirt`; not what is `skin_tight` or ends below its band). Toward the hem its pleats stand up to 5 cm
outside a lab coat, so the two share the room (`over_skirt.rs`): the coat opens by at most 3 cm, the pleats close for the rest, and below the coat's hem
the skirt opens again over 5 cm. The check is our own: two colours of thread cross in a twill, as a loom does it.

### A summer dress (made 2027-01-01, drawn outside the game, not seen in it yet)

Cotton to the knee with short sleeves and small cream flowers: `scripts/gen-dress.js`, its row in `data/characters/dresses.ron`. It is the lab coat's
cut once more, with numbers of its own (`CUT`: how far down, half a sleeve, a wide round neckline, drawn in at the waist, soft flutes below) and no
strip, collar or pockets. Its skirt has a lining, so from below one sees cloth, and its hem is a fold. The flowers are strewn over the cloth itself,
by distance in space and not in the picture, so none is cut by a seam or drawn out. It hides the trunk and the upper arms; the legs of the space suit,
or of trousers chosen with it, stay. It is the first garment whose skirt needed the legs to push it: see "Clothes that move".

### Swimwear (written 2026-12-31; seen in the game 2027-01-01)

Code and data: `scripts/gen-swimwear.js`, `data/characters/swimwear.ron`, `assets/models/characters/swim/`,
`Garment::skin_tight` in `crates/humanity-animation/src/look.rs`. A one-piece swimsuit with wide straps and short legs, and swim shorts
from under the navel to the middle of the thigh, for adults, of any pattern and in any colour the person likes ("Patterns on cloth", below).
A body is judged in them.

- **With everything off an adult wears it** (2027-01-01, `dress_for`): the suit's None and no clothes give the body's own swimwear, real
  cloth. Before, the skin itself was coloured as a shirt and trousers then, which looked like a ragged shirt without thickness. Whoever
  does not look like an adult keeps the suit, always.

- **It lies on the skin at every shape.** Bare skin is drawn as a smooth surface through MakeHuman's points ("A finer body", below). Each
  point of the cloth is a fixed blend of those points, the one that gives its place on that smooth surface, then 1.6 mm out. No slider
  and no better base body needs it made again.
- **The cut is a formula** (`CUT`: above 0 is cloth, 0 its hem), and the cloth is cut along it, so a hem is a line and not steps of faces.
- **The skin ends 1.5 mm inside the hem,** and covers no region whole. A region that is covered whole is drawn as made, not finer, and his
  chest above his shorts would be. The file lists the points whose faces all lie that far in (`hidden`), and for the faces a line 1.5 mm
  inside the hem crosses how far in their corners lie (`under`): `look.rs` cuts the skin along that line once it is as fine as it
  gets. Left out by whole faces only, skin reached 2 cm in, and between the legs of somebody who crouched, sat or climbed it stood before
  the cloth (2027-01-01). What is left of it lies 9 mm under the cloth (`TUCKED`).
- **The skin beside a hem goes with the cloth's bones** (`GoesWith`), all of it under the hem and a millimetre out of it, none 12 mm out. With
  bones of their own the two parted in a stride, by up to 8 mm at a neckline; with the same bones they cannot. Only for cloth that lies on
  the skin: tried on shirts and trousers too, it made them worse, as loose cloth lies now nearer and now farther.
- **Nothing shows through it in any movement:** `no_skin_comes_through_the_swimwear` asks it standing, in two strides, a crouch, a seat and
  a climb, near and far, on three bodies, straight up from the cloth. Only the fold of an armpit may give way, by 5 mm (4 measured).
- Across the seat and between the legs the cloth is pulled straight, less so towards a hem, where skin is drawn close under it.
- **Adults only.** `player_look::grown_up` says who looks like one: a known body, a known adult age of skin, a head not made much younger,
  and under 1.45 m one not made younger at all. Everybody else keeps the space suit on whatever they chose, as `DressChoice::grown_up` is
  false unless it was worked out. An adult wears swimwear in place of the suit; shorts made for a man's body do not take it off a woman.

### A body of one's own, by files alone (written 2027-01-01; not yet seen in the game)

Anybody can change what a body looks like at home, with a text editor and the programs they like, as everything else in the game.

Code: `crates/humanity-animation/src/own_body.rs`, `look_textures::read_own`, `gui::characters::KnownAs`. The guide: "Change the body" in
[characters.md](../user/creating/characters.md); `src/engine/own_body_tests.rs` does what it says in a copy of the files.

- **A line in `characters.ron` and a file of four lines.** It names the body it is `like`, and says only what is different: its `points` (an
  .obj) and its `skin` (a picture). Neither needs to be there: the game writes both as they are now, to begin from.
- **The points are MakeHuman's first 13,380, in their order,** and clothes, hair and sliders hold on to them by number. What helps the skin (what
  clothes hang on, the eyes, the joints' marks) goes with the skin round it, and a joint is the mean of its marks as ever.
- **Nothing refuses a model or a skin** but a count that does not fit. A mistake leaves the body it is like, and the log says what it is.
- **Nothing of it is sent.** Others are told the body it is like (`KnownAs::for_others`).
- **`nothing_on`** is a line in `characters.ron`, for one's own figure alone. How somebody else is seen is theirs to say.
- **One rule stays in code:** a body less than 1.5 m tall, or less than 7.05 of its heads, is no adult's (`an_adults`; ours are 7.5), and whoever
  is no adult keeps the suit and ordinary clothes on.

### Patterns on cloth (written 2027-01-01; not yet seen in the game)

The operator: "Plain swimwear works. Maybe something HumanityOS themed? Like US Marine Corp but, for the fleet? Or there could just be
procedural designs. That way it's not all just simple colors. Simply colors + complex"

Code and data: `data/patterns/`, `crates/humanity-core/src/patterns.rs` (the form, and `Worn`: what somebody wears of one),
`crates/humanity-art/src/cloth.rs` (the painter), `src/engine/worn_patterns.rs`, `src/gui/pages/showroom/swimwear.rs`,
`scripts/lib/cloth-plane.js`, `data/art/sewn_letters.ron`, `data/art/signs.ron`. The guide: [patterns.md](../user/creating/patterns.md).

- **One form for the ship's paint and for cloth** (`docs/design/ship-looks.md` (planned)): a ground and layers, each of one kind. Cloth adds the kinds
  `Bands`, `Scales`, `Leaves`, `Stars`, `Brush` and `Mark`. A file says what it `suits`.
- **The cloth is laid out flat** (`cloth-plane.js`), in metres round the body and over the floor, each triangle turned and never stretched, as far
  as that goes: lengths stay within a fifth. So a pattern runs straight over the side seams. Its joints are at the middle of the back, on the
  shoulders and between the legs, where real ones are sewn. `<id>.plan.ron` beside the garment says where its hems and side seams lie.
- **Painted once, on the person's own computer,** off the frame, for everybody near who wears the same, into the same slots as every garment's
  picture. It costs a frame nothing beyond that slot: 2.7 MB at 1024 dots a side, 11 MB at 2048. Worked out in the cloth's shader instead it
  would cost every pixel of cloth in every frame, and a pattern of leaves has nine of them to ask at each.
- **From far away** it is one colour, the picture's mean.
- **The fleet's sports kit** is what everybody wears until they choose (`AT_FIRST`). Our own star and letters only.
- **A wearer's own:** colours, size, turn and a number that lays the pieces out another way. What stands at a place of its own, as the kit's
  stripe and its letters, keeps it. "Surprise me" picks all of them, the ground clear of the wearer's skin.
- **What is sent** is the pattern's name and those, never a picture. A pattern others do not have is sent as plain cloth in its first colour.

## Layers: everything worn or held (first rows built 2026-12-24)

The operator: "I figure the suit could just be an extrusion of the skin for adding thickness? Then armor/technical pieces can
be put on top? ... With the option to be looser/bridge gaps. Like the difference between a loose fitting hijab and a skin
tight balaclava?" And: "So realistically we could just have "layers" ... Armor would be layers too. Even a held shield could
be layered and armor. Like steel plate with that ceramic stuff on top with energy shield."

So there is one list, `data/characters/layers.ron`, and every new thing to wear is a row in it, not a system of its own. A
layer has a place in the order from the skin out (the rows of `body_layers.csv`, the plan of [loadouts.md](loadouts.md)), a
**cut**, and a **stack**: its materials from the inside out, each with a thickness in millimetres. Each layer lies on what is
under it, whatever that is.

| Cut | What it is | How its shape is made |
|---|---|---|
| Close | The space suit | The body's own surface moved outward |
| Rigid | A plate | Bent once to lie over what is under it, then stiff |
| Hung | A skirt, a coat, a hijab | Planned: cloth that falls from where it is held |

**The suit's one slider, from skin-tight to bridging** (`layers::Net`). The cloth is a net under tension. It may lift off the
body and never sink into it, so it goes straight across a hollow and touches what stands out. The slider sets how wide a
hollow it stands across: none; 35 cm at the middle, where the armpits, the waist and the small of the back are evened out by
up to about 4 cm; 2 m at the loose end, up to about 6 cm, and 6 mm of ease all over. Three things had to be found out:

- Tension in every direction at once leaves a waist as it was: pulled both ways, a saddle stays a saddle. So it pulls first
  round the limbs and the trunk, then along them.
- In a crease the outward directions cross, and the cloth could not rise there. They are evened over their neighbours first.
- A slanting thread pulls both ways and holds the cloth down in the hollow, so a thread's pull is the fourth power of how
  well it runs along the tension. With the second power the loosest suit rose 12 mm in a hollow of 40.

Hems stay on the body, and under other clothes the suit stays tight: the clothes press it, and it cannot come through them.

**Plates** (`layers::plate`). From outside, 169 lines are sent in to find what lies under the plate: the skin, the suit and any
clothes, only of the parts of the body its mount lies on, so an arm that hangs beside it does not count. (MakeHuman's
clothes hang on helper points of its mesh; `BaseShared::lies_on` says which part of the body each one is nearest.) One gentle bend is
fitted to them by least squares and lifted until nothing stands through. Then each material becomes a slab with a rounded rim,
set back a little from the one below, so the layers show at the edge. A plate therefore fits every body, slider, muscle and
shirt by itself, needs no 3D model, and moves with one bone.

- **The mounts** are the suit's: front, back, both sides, both shoulders, the collar. Their kinds are those of
  `mount_kinds.csv`, so what fits there is what `attachments.csv` fits there, and a test holds the two together.
- **Six plates so far**, all real items of `items.csv`: ceramic, steel and polyethylene for the front and the back, small ones
  for the sides, aramid for the shoulders and the collar. Sizes are the items'. Thicknesses are worked back from each item's
  weight, so they are estimates.
- **Choosing them:** in the wardrobe, under "Armor on the suit", by mount. It is looks only so far, and the page says so:
  protection comes with the loadouts' rungs, which then read the same rows.
- **Others see them:** a plate is one more entry in the look's outfit.
- **Cost:** a full set of seven is 5,232 points and 7,848 triangles. The room kept for people's own meshes grows by about
  6 MB of video memory. All of it is built with the person's mesh, off the frame.

Limits: from 15 m on (the shared body) plates are not drawn. A plate does not bend at the waist or press into a seat's back.
Next rows, in this order: a held shield (a rigid stack in the hand, with an energy layer outside), pads at the knees and
elbows, then the hung cut.

## Hair from a recipe (first rung built 2026-12-25)

The operator, 2026-12-24: "How are we going to do hair? Can we have dynamically growing hair? I'd love to be able to stylize
it in all kinds of different ways super easily. Like long straight vs afro bushing. more oil, less oil, dry, wet, etc."

A hairstyle was a finished model; there were ten, and nobody could change one. Now hair grows out of the head from a few
numbers, so any style can be longer, curlier, fuller or parted elsewhere, and a new style is one line in a text file.

- **The recipe** is `data/characters/hair.ron`: where hair grows on a head (the hairline), a table of how hair behaves
  from straight to tight coils (how wide a curl winds, how far it goes in one turn, whether it falls or stands, how it
  frizzes), and the styles. A style is its length on top, at the sides and at the nape, how curly it is, and where it has
  them, a parting, a fringe, a level cut or a cut to a ball. Eight so far: long and straight, long waves, ringlets, afro,
  short coils, short with a side parting, a bob, a fringe. MakeHuman's ten models stay beside them. The crew and the
  people of a town wear both, picked by who they are and never by their skin (`dress` in `characters.ron`, since
  2026-12-25; before that nobody but the starting faces had grown hair).
- **How it grows** (`hair.rs`): some 700 roots are spread evenly over the scalp inside the hairline. From each a line grows in
  short steps: out of the skin, the way the style combs it, bending down as fast as its curl lets it. It lies on whatever is
  under it, the head, a collar or a shoulder (which it slides off), so it fits every head, body and shirt. A strip of the
  strands' picture then follows each line and winds round it where the hair curls. Short dark strips close to the scalp
  give the hair its depth, and small stray ones keep the hairline from starting all at once. The head is
  painted in the hair's colour up to the recipe's own hairline and is skin outside it, whatever the body's own painted
  scalp covers (it ends in blocks, two centimetres over the ears). Short hair is trimmed at the line, round the ears and at
  the nape (`past_mm`); the dark short strips under it end 5 mm inside the line, or they are seen by themselves past it
  (2026-12-26). Between the hairs it is the
  skin's colour in the hair's shade, and beside a parting the hair lies close at first, so a parting is a fine line.
- **The scalp darkens gradually** (2026-12-25): from the hairline inward the skin takes the hair's shade over 13 mm, with a
  little grain, because hair is thin at its edge. Painted in one shade it ended in a hard line at sideburn and nape
  (`PersonMesh::hairline`, `scalp_material`).
- **The hairline goes round the ear** (2026-12-25): 8 mm over its top, a sideburn before it, and bare skin no further than
  15 mm behind it. Until then it passed 48 mm over the ear, over the widest place of the skull, which left short hair with a
  bald arch (BUG-831). The test takes the ear from the head itself: the points the ear's own slider moves.
- **Six sliders** in the group Hair on the character page, shown while a style from the recipe is worn: length, curl, fullness,
  frizz, parting, hairline. Each is one more detail value, so others see it, and the relay clamps it.
- **It moves** with the head, and lower down more and more with the chest, so long hair stays on the shoulders when the head
  turns. It does not swing yet.
- **Its picture** is our own drawing (`scripts/gen-hair-sheet.js`): eight bundles of hairs side by side, from full and straight to
  springs. The hair's colour, light and soft edges are those hair had already.
- **Tight coils are springs.** The hair of an afro winds into springs a few millimetres wide, much finer than a strip. Until
  2026-12-25 each strip, 34 mm wide, was itself wound every 15 mm in three straight pieces: a heap of folded shards that from
  close by was one black shape. Now the strips run smoothly outward and the springs are in the picture, each of ten hairs side
  by side, light where a turn comes to the front and dark at its back. A spring is as tight in short hair as in long, because the
  picture's height always stands for 170 mm of hair and a short strip shows its lower end. An afro has 1000 such strips for the 560 it
  had, with about as many triangles as before (21,600, counted on the female body; `springs` in `hair.ron`).
- **Coils and waves shine softly.** The shine runs along one direction for each piece of a strip, which is right for straight hair. In a
  coil the hairs point every way, and the first close picture of an afro showed a heap of flat shards in the sun. Beside
  each bundle the picture now says how far its hairs wind, and the shine is spread that much wider. Coiled hair is also
  darker towards its root, where it lies in among the rest.
- **Waves and curls are round.** A strip runs as a smooth curve through its line's points, and a wave is drawn with nine pieces, a
  ringlet with about seven to a turn. Until 2026-12-25 they were four and two, and from close by they were zigzags.
- **Every light is on it**: the lamps, and what stands round it, as well as the Sun ([surface finishes](surface-finishes.md)).
- **Cost:** at most 27,000 points and 25,000 triangles, each seen from both sides; a style that wants more gets fewer pieces to a
  curl. That is 1.1 MB more on the graphics card for each of the 17 nearest people than with 16,000 and 14,600. It is grown once, off the frame, when the look changes. All styles share one picture, 2.7 MB.

Next, in this order: wet and oily hair (darker, in clumps, a sharper shine); growth of
about 1.25 cm a month and cutting it, with a switch that turns it off. Then braids, locs, twists, a ponytail and a bun, brows and
beards the same way, and fur. Limits: a hat does not press the hair down; past 15 m hair hangs still.

**Hair farther off** (2026-12-28). From 15 m on, and behind the nearest 16 people, one body serves everybody, and its hair was paint
on the scalp: somebody with hair to the waist was shorn at 16 m and had it back at 14. Now they wear the same hair with fewer and
wider strips (`far` in `hair.ron`: how many, how wide, how many pieces, how far off the clothes). It is grown by the same code from the
same roots into the same locks, and thinned afterwards, so outline and color stay as one walks up; a test holds the two outlines within
3 cm of each other. One copy on the graphics card serves everybody who wears that style on that body, moved by each one's own bones
(`shared_hair` in `wardrobe.rs`, `Wardrobe::hair` in `src/engine/shared_clothes.rs`); somebody's own slider values make a copy of
their own, in quarters. MakeHuman's ten models are there as they are. Under it lies the scalp, in place of the painted shell that stands
6 mm off it, with the recipe's hairline. `far: (on: false, …)` brings the paint back.
Cost, thirty people 18 m off in Town 1 (2026-12-28): 38 to 39 ms a picture, 37 with the paint, 35 with nobody there;
with `share` 0.45 and `most` 300 the hair cost 4 to 6 ms instead of 2.

**Long hair lies on the shoulders** (written 2026-12-31, not seen in the game yet; the operator: "Seems the hair and body 3D models don't want
to touch", "With a large bust size the long hair clips through the shirt"). Fullness stands hair off the head. Past the jaw it comes down
within 10 cm to what it falls on: 3 mm for the locks from low on the head, 9 mm for those from the crown, and a curl's own width more
(`lies` in `hair.ron`). Where that faces up it settles on it (`settles`): a lock that slid off a shoulder flew on and hung 17 mm clear
of the shirt. Under the chest and the shoulder blades it hangs free. Where it lies it goes in steps of 2 cm instead of 4.5, because the long ones went straight through a shirt's round
back, and the middles of a garment's large faces count as cloth too. Moving, it goes with what it lies on (`On`, `hair_moves.rs`): arms
that come down take the shoulders' cloth about a centimetre down, and hair that went with the chest's bone alone stood clear of it. A test grows it on the shipped body in a shirt, at both ends of the
chest and the fullest hair.
And what lies there is carried, so it pulls on nothing, and the cloth holds it (`grips` in `hair.ron`), less and less as it leaves the
shoulder (2027-01-01). Before that the weight of long hair drew it straight across the hollow between neck and shoulder, and on somebody
standing, whose chest leans a little, it slid 1 to 3 cm down the slope. Half of it was then within 23 mm of the shirt where 13 is how it
was laid; now within 12.4. Twelve settings were measured: 20 a second is the softest that does it, and firmer ones bring nothing.

## Single hairs up close (built 2026-12-25)

The operator, 2026-12-25: "Hair is also a big one." People look at it and "possibly see low res hair". A strip with a picture of hairs on it is right from across a room; from half a metre it is a strip. So whoever stands close has their
hair drawn hair by hair. Files: `data/characters/hair.ron` (`single`), `crates/humanity-animation/src/strands.rs` (the strips
in runs), `src/engine/single_hairs.rs` (who, and how much), `src/renderer/strands.rs`, `assets/shaders/strands_vs.wgsl`.

- **The strips are the guides.** Nothing new is grown: the graphics card makes each hair from the strip it lies on, as a ribbon
  that turns to the eye and is never thinner than a pixel. So every style, slider and movement works as before, and there is
  nothing to load. A head keeps only the list of its strips, 97 KB.
- **What makes it look like hair:** the hairs of a strip draw together into four locks, a lock is round (2.5 mm deep), each hair
  strays a little and one in fifteen a good deal, each has its own tone, those deep in a lock see less of the sky, and each
  ends in a point, a little sooner or later than the next.
- **No two locks are alike** (2026-12-28, `uneven`). Four locks to every strip, all drawn together from the same height as closely,
  hung as a row of strings with gaps between them. Now a strip has two to five; one draws together early and closely, the next late and
  hardly; some hairs keep to none and lie between them; a lock ends as a brush does, at a height of its own, and has its own tone; and
  some hairs are twice as thick as others. The number of hairs is what it was.
- **A mass, and no shell of wires** (2027-01-01, not yet seen in the game). The operator's picture, hair "like wire": loops on the crown with
  the sky between them, every hair as thick and as bright as the next, a hairline like a comb. Counted first: the triangles were not the cause, one
  long head asks for 1 to 2 million of the 3. Four things were. The strips of one place all lay in the upper 40 percent of its height, with the fullness
  slider at its end 28 to 46 mm off the head and nothing beneath: now they lie at every height from 15 percent up (`lies.lowest`). Some hairs are
  twice as thick as others, which from where a hair is thinner than a pixel showed as wires one and two pixels wide: that difference comes in only as
  close as one can see it. The light that reaches a place in the hair was one number for all hairs of a lock: now those on top have up to
  1.4 times of it and those beneath as little as 0.6. And the strips along the hairline have a quarter of the hairs, as many as
  the rest from 16 mm inside it (`single.edge`).
- **A narrow strip has few hairs** (2026-12-26, not yet seen in the game): they are counted for the head's middle strip, and a
  narrower one has fewer, as many for its width. With as many in each, the 2 mm wide stubs at the nape were solid dabs.
- **Tight coils are drawn as springs**, two hairs to each, wound as the strip's picture shows them: every one with its own width,
  tightness and hand, dark where it turns inward. They come over the last 4 cm of a strip alone, and the strips stay whole
  behind them. Drawn without the strips, an afro had holes in it, and all of its length hair by hair would be five times the
  triangles for what nobody sees. About 0.9 million triangles for an afro, 0.4 for short coils.
- **No jump.** Between 2.4 m and 1.6 m the strips dissolve while the hairs come in, each taking the pixels the other leaves.
  Zoomed in twice, that happens at twice the distance. Hairs come one at a time as you walk up, and none ever moves
  to make room. In a mirror your own head counts from the glass and back; there the strips go only once all the hairs are in.
- **What stays strips:** the shadow the hair casts (from the strips, whole, always), the short dark strips on the scalp, everybody past
  2.4 m, anybody on a planet's surface, and the pictures a room's glossy things mirror (nobody is in those).
- **Cost.** Two passes over the same hairs: depth first, then light only where that depth stands. Settings, Graphics, "Single hairs"
  offers Off, Some (24 hairs a strip, 0.9 million triangles) and Full (64, 3 million); that many for all the heads in the picture
  together, and past it every head has fewer, thicker hairs. 1 MB of graphics memory. The time it takes at one, four and sixteen
  heads is not measured yet. Showcase `single_hairs`: `off`, a level's id, `auto`.

- **Lashes are drawn the same way** (`crates/humanity-animation/src/lashes.rs`, `lashes` in the same file). A card with a picture
  of lashes stood round the eye as a black border. For whoever stands close a row of strips grows out of each lid's edge as
  that person's face has it, long and turned up on the upper lid, short on the lower, thinning to a point over two thirds of
  their length, and in pairs of small locks. They hang on the lids' own joints, so they go with a blink, and take their colour
  from the hair. Each of the four kinds has its own length. From further off it is the card.

Next: brows from the same hairs, a picture of twice the size for the strips further off.

**Long hair falls in locks** (built 2026-12-26). Hung strip by strip, long straight hair made two
smooth curtains beside the face, cut at one height. Now what grows within 3 cm belongs to one lock: its hairs come together the
further down they are, locks differ in length by up to 30 percent, and at a shoulder a lock from the front may slide behind it
and one from the back before it. Each style says how much (`locks` in `hair.ron`; the bob and the fringe, cut straight, have none).

## Hair that moves (written 2026-12-25)

A strip of hair stood where it was combed, as part of the skull. Files: `crates/humanity-animation/src/hair_moves.rs`, and
`moves` in `data/characters/hair.ron`, where every number is.

- **Some fifty strips of a head are guides**, chosen as far from one another as they can be. Each is a row of points 4 cm
  apart that swings, falls, trails behind a walk and comes to rest. Every other strip goes with the two guides most like it, and
  every single hair with its strip. So the whole head moves for the price of a hundred threads.
- **What holds a point**: hair that lies on the head goes with it, held by the hair round it. Hair that hangs free swings as a
  pendulum of its length would, and hair that stands by itself, as tight coils do, is stiffer. A bowed head lets it hang straight
  down. The air slows it, and stirs it a little when all is still.
- **It goes round the head and the shoulders**, not through them: how far each reaches, by direction, is measured on that
  person's own skin and clothes. (The arms are left out: they hang lower than the body is made with.)
- **The graphics card knows the points as joints**, after the body's own and the face's. So shadows, mirrors, the light through
  the hair and the smoothing from frame to frame needed nothing new.
- **Who**: everybody with a mesh of their own (the nearest sixteen, and you in a mirror). Hair shorter than 7 cm stands still.
- **In a tram** the air goes along, and so does the hair (`carried`; loose cloth the same way, 2026-12-26): it hangs as it does on
  the square. On a planet, where the ground goes by under a body that stays put, both trail behind a walk as they do aboard: hair, cloth
  and planted feet are given the same way the ground or the tram's floor went (`took` in `draw_people`, 2026-12-26).

Not yet: wind, a hand that strokes it, and hair that catches on a collar.

## Clothes that move (written 2026-12-25)

Cloth went with the bones under it as if it were painted on. Files: `crates/humanity-animation/src/cloth_moves.rs` and
`data/characters/cloth.ron`.

- **Where cloth stands off the skin it moves by itself**: up to 280 points of what somebody wears, 5 cm apart, each pulled to
  where the body would have it, a little late and a little past it, and held by its neighbours. The cloth between goes with the
  nearest four. Where it lies on the skin (nearer than 11 mm) nothing changed.
- **It never goes into the body**: a point may swing as far as it stands off the skin, half as far again outward, and no further
  in than the skin. So nothing has to look for places where cloth and body meet.
- **The further off the slower**: a wide hem swings slowly, a loose sleeve quickly.
- Its points are joints to the graphics card, after the hair's.
- **Round both legs the front lies on the leg before and the back on the one behind** (2027-01-01). Made, the middle of a skirt or a coat goes with both
  legs by halves, and the leading knee came out of it in every stride: of a coat 60 square centimetres walking, 110 jogging. Now all of it that is on the
  legs moves by itself, and from the hips down it goes over to the leg that is further forward in front, to the other one behind (`lead`). What a
  thigh or a shin would still come through it pushes out, `leg_mm` clear of it: each is taken for a limb as thick as what is drawn on it, asked in
  eight directions at five places (`Limb`). Walking, jogging and sitting no leg comes through a dress or a coat any more
  (`a_leg_pushes_the_skirt_it_would_come_through`). In a deep crouch spots of it still do.
- **What goes round both legs** is found from the cloth (`round_both_legs`): its lowest edge does, or, where the hem is a fold, its lowest 3 cm are one
  band across both with an opening between front and back (a swimsuit goes through between the legs there).

Next: a deep crouch, folds that come and go with the movement, wind.

## Light through hair (written 2026-12-25)

Fair hair went dark and striped in the Sun and dark hair was one flat black at night. A shadow picture knows walls only, so each
strip put the next in full shade, and nothing at all came through a head of hair to the eye.

- **Each hair takes a part of the light and passes the rest on.** Fair hair passes on most of it and black hair little, and each
  hair on the way gives the light more of its colour: light through a blond lock is golden.
- **How many hairs lie in the way is counted once**, when somebody is dressed (`crates/humanity-animation/src/hair_light.rs`): the
  hair goes into a grid of 6 mm cells, and from each point of it 32 rays go out. The head, the neck and the clothes stop them. Each
  point keeps four numbers: the way it is most open, how much light comes from there, and how much from the other side.
- **Every light is let through by them**: the Sun, the lamps, the street's lamps and the light from all round (`hair_lets` in
  `pbr/88-surface-finishes.wgsl`). Shine straight off a hair fades faster than the light passed on from hair to hair.
- **The shadow pictures still count for everything else.** They are asked 30 cm nearer to the lamp, past the person's own hair and
  head, so a roof or somebody beside you shades your hair as before.
- The four numbers travel where a flat wall's corner is told of its hard edges, so no vertex grew.

Limits: something within 30 cm of the hair that is not the person's own (a hand, a hat, a wall leaned on) shades only its
outside; and the numbers are of the hair at rest, which is right as long as hair does not swing.

This is the first step of Zinke, Yuksel, Weber and Keyser, "Dual Scattering Approximation for Fast Multiple Scattering in
Hair" (2008): light counted by how many hairs it has passed.

## A finer body: subdivision (written 2026-12-30)

The operator: "I think we need to increase the polygon count, especially around the breasts as it looks super block[y]" and
"Would we just do a subsurface modifier like Blender?" Yes. MakeHuman's body has about 28,000 triangles, 8,232 of them in the head and
4,616 in the whole upper body, whose points lie some 18 mm apart before a slider stretches them.

- **What runs** (`crates/humanity-animation/src/finer.rs`, called from `look.rs` `build_person`): Loop's subdivision surface, last,
  after every slider, on a person's own mesh only (the people near you, and you). The first pass splits every triangle in the regions
  `data/characters/finer.ron` names, the next only sides still longer than `longest_mm`, the longest first when `most_points` is short.
- **Where:** bare regions only. Under clothes and under the space suit the body stays as made, because cloth is bound to the made
  points and the skin must stay inside it. NEXT: the suit and the clothes follow the smooth surface too, and are made finer themselves.
- **Its edge** (neck, wrists, ankles, a hem) keeps its points, and the coarse triangle beside it is cut at the same new point with the same bones,
  so nothing opens when the person moves.
- **Room:** everybody's place in the own-mesh pool is as big as the largest dressed person, and who is bare there has the clothes' share free.
- **In the app** (written 2026-12-31; the operator: "is there only one subsurf level or can i adjust it freely?"): Settings > Graphics,
  "Smoothness of bare skin", 0 to 3 times the file's points (`FinerDef::of`: the longest side shrinks as much, and it goes over the body
  as often as that takes). `CharacterLibrary::finer_room` caps it at what a person's place has left beside what they wear: until then a
  mesh past its place was not drawn, and the coarse shared body stood in for it. No more memory at any value. Showcase `skin_smoothness`.
- **The clothes too** (written 2026-12-31, not seen in the game yet; the operator: "it seems like the clothing is kind of blocky/low poly
  around the breasts", "There's a weird deformation"). Cloth a large body stretches by more than 5 % is evened out first, as real cloth
  spans what is under it (`finer::even`: in and out again, so it keeps its room; hems stay, and where the cloth
  lay within 12 mm of the skin it comes no nearer), then every side longer than 12 mm is split
  on the same smooth surface as the skin (`finer::finer_cloth`). Cloth that swings, flat cards, shoes and hats stay as sewn. Outside the
  game, over the front of the chest, 95 of 100 neighbouring triangles turn less than 11 to 15 degrees, as sewn 25 to 36, and no more skin
  comes through than before on any of the twelve outfits. Its numbers are `cloth: (evened: 12, longest_mm: 12.0, most_points: 9000)` in
  `data/characters/finer.ron`; a file without that line has these. The smoothness slider moves them as it moves the skin's.
- **A shirt hangs from a large chest** (written 2026-12-31, not seen in the game yet; `crates/humanity-animation/src/falls.rs`): sewn to the
  skin's points it went in under the chest and between its sides like paint. Its front now runs back from what stands out by at most 0.8 metres
  a metre, downward and to the sides (`falls` in data/characters/cuts.ron). Only what a slider adds counts, so on the body as made it lies as
  sewn; sport tops, swimwear and the space suit cling, as they do.

### Bones and cords under the skin (written 2027-01-01, not yet seen in the game)

A collarbone is 12 to 15 mm wide and the body's points lie up to 19 mm apart, so no shape of the body can hold one, nor the two cords of the neck
that run from behind the ears to the notch of the throat. Without them the neck was a tube. The finer skin can hold them: each is a line
in the recipe (`bones` in `data/characters/recipes/person.ron`), and `crates/humanity-animation/src/near_skin.rs` lifts the skin over it.

- **Measured on the body as made.** Each point of the finer skin knows where it lies there, and is measured to the line: how far beside it, how far
  along, and whether the line runs behind the skin within `deep`. So the bone stays in its place whatever the sliders do, and goes with the skin
  in every movement. (Measures blended between the body's own points came out in steps, as did measures to the line's corners.)
- **The skin there is made twice as fine** as elsewhere (sides of 5 mm instead of 10; about 900 points more for a person).
- **The ridge is `out` high**, 3.5 to 4 mm, with a hollow on one side and a shallower one on the other. The thinnest person shows a third to half
  as much again, the heaviest a fifth to a third (`thin`, `heavy`).
- **Only where the skin is bare**: under a shirt nothing is lifted, on the head nothing either, and within 6 mm of a swimsuit's hem the skin stays as it is, whole from 20 mm on.
  A body drawn as made (`finer.ron` with fewer than 2 passes) shows none.
- **Kneecaps and the cord under each** are lines of the same kind (2027-01-01, drawn and not yet seen in the game): a knee was a smooth cone. 5 mm
  high, hollow on both sides.
- Test: `collarbones_and_kneecaps_show_through_bare_skin` (on both sides alike, nothing moved elsewhere, no side open).

## Faces toward a photograph (written 2026-12-28; not seen in the game yet)

The operator, 2026-12-28: "We need to get people closer to photorealistic looking." What each step is, and where it lives:

- **A face shades itself without steps.** A shadow picture 1.6 mm a dot drew triangles and steps on a cheek. Now each point of a head's
  skin and of its eyes keeps the part of the world it sees past nose, brow, collar, hat and hair, as a cone (a way and an angle),
  worked out once when the person's mesh is made (`crates/humanity-animation/src/skin_light.rs`; ambient aperture lighting, Oat and Sander
  2007). Sun, lamps, the ship's strip of light and the sky all go through it (`assets/shaders/pbr/88-surface-finishes.wgsl`, "Light on a
  face"); the shadow pictures still say what stands further than 36 cm from the face (half a metre low on the neck: past the whole head). On the chest and the back, where the told shade ends, both
  answers are worked out in full and mixed (since 2027-01-01, BUG-933). Under open sky on a planet the Sun's shade stays the
  shadow picture's.
- **The ship's strip of light is as long on skin as it is overhead**: six places along it, and one long shine.
- **A face is not one colour.** Nose, ears, cheeks, chin, lips, eye sockets and forehead are a list in
  `data/materials/surface_finishes.ron` (`places`): what was measured on light skin and on dark, as a difference from the face's mean,
  less what the picture already holds. On dark skin cheekbones are darker, not redder. Blood, pigment and oil also lie in blotches of
  a few millimetres, and the shine has holes where the pores are.
- **Two halves that differ.** Every face of the wall gets seeded values for MakeHuman's asymmetry sliders (`uneven` in `faces.ron`): 0.6 mm
  from its own mirror image, as measured on 350 adults. A row that names a slider keeps its own value.
- **Brows are single hairs** close up, out of the skin where their picture has them (`crates/humanity-animation/src/brows.rs`; `brows` in
  `hair.ron`: how long, how steep, and each brow's shape measured off its picture).
- **Brows and lashes are never thinned, and darker than the hair** (2027-01-01). The operator's picture showed "a few scattered red scratches". Worked
  out, not yet measured in the game: a thin style of brows, whose hairs were each narrower than a pixel and so mostly left out, and nothing under
  them. One head with long hair asks for 1 to 2 of the 3 million triangles, so in that picture none was thinned for them. Among several such heads
  it would be, and brows and lashes, a hundredth of it all, keep their hairs there too. Under a
  brow's hairs half of its picture stays (`under`), which stands for the roots and the hairs too fine to see. And both have a `tone`: how much of
  the light of the head's hair, and how much grey. Red hair has brown brows, not red ones.
- **Hair**: darker at the root than at the tip and one hair more than the next; a parting two to three millimetres wide that wanders; more and
  shorter fine hairs at the hairline, lying every way; blond with a hue of 77 to 79 degrees (it was 72).

Each by itself off: showcase verbs `skin_light`, `pores`, `own_eyes` and `single_hairs`, value `0` (`off` for the last).

Next, once it has been seen: the wet line and pale lines at closed lids and mouth, brows that lift with the gaze, the head that follows a
long look late, and light the shoulders and collar throw back on the neck.

## A wall of faces to start from (built 2026-12-25)

The operator, 2026-12-24: "Could we do a present like white, black, asian, etc.? Or by nationality? I feel like if we do it
right it'll feel incredibly inclusive to people. We got male/female. What not the other things."

A list of races leaves people out, and one face for a nation says that its people look alike (decision 13 of
[character animation](character-animation.md)). So the look editor opens with a wall of people instead: 63 of them, from
18 parts of the world, at least three very different ones for each, women and men, young to old.

- **Click one** to start from them, or up to four to mix them like a family. "Another mix" gives a brother or a sister: each
  part of the face (nose, mouth, chin) takes more of one parent or of another. Hair, brows and eyes come from one of them.
- **Face, skin, hair and body are taken each on its own**, so none of them belongs to another. What is not taken stays
  one's own, and "Back to my own look" brings everything back.
- **Nobody is first.** The places and the faces in them hang in a new order each time, and a new character starts as
  anybody from the wall.
- **The data** is `data/characters/faces.ron`: a row for each person, with nothing in it but the page's own sliders and colours.
  Every one of them is made up; no photograph and no real person was used. A picture for each is in
  `data/characters/faces/`, taken in the game (2026-12-25), so what one picks is what one gets. A new row, with or without a picture, is on the wall at once.
- **What comes out is an ordinary look** (`humanity_core::faces`), so the server and everybody else see it as they see any other.
- **The shapes** still come from MakeHuman's three blends, which are few. What tells the faces of a place apart are some 60
  detail sliders each.

Before it is called finished, people from those places have to look at their faces and say what is wrong. Still missing, for
everybody: freckles and birthmarks one can place, vitiligo, scars, glasses, hearing aids, prosthetic limbs and wheelchairs.

## Folds in cloth (built 2026-12-25)

The operator, with a picture of two people on a home street: "Are we missing from PBR textures/shaders?" Partly. The jeans in
that picture have their folds in a relief picture; the T-shirts above them had an empty one, and so did a pair of joggers and
the whole business suit: eight pieces in six outfits, each as smooth as painted plastic.

- **The cloth is let hang, once.** `scripts/gen-cloth-folds.js` takes the garment and the body it was made for, cuts the
  garment's surface into pieces of about 4 mm, makes its cloth a little larger than that surface, lets the arms down from the
  pose it was modelled in, and lets it fall under its own weight between the body and how far it may stand off. It folds
  where cloth does: under the arms, across the waist, down the back. This is the method of Müller and Chentanez,
  "Wrinkle Meshes" (2010). All six take about 40 seconds.
- **What it writes** is `<id>_folds.png` beside the garment's other pictures: how the folds lean the surface, and in the
  alpha how much light gets into them. `scripts/gen-makehuman-look.js` adds the lean to the garment's own relief (its seams
  stay) and takes the lost light off its colour. **Nothing costs more in the game:** the same textures, the same shader.
- **The cloths are data**, `scripts/cloth-folds.json`: a jersey has 6% to spare round the body and bends easily, a suit
  jacket 2.5% and is stiff. To give another garment folds, name it there with a cloth and run both scripts.
- **A test keeps it so:** no shirt, jacket or pair of trousers may be one smooth sheet (`scripts/tests/cloth-folds.test.js`).

Limits: the folds are those of somebody standing with the arms down, and stay as they are when a knee or an elbow bends.
Next: folds that come and go as the body moves, from the same method on the graphics card for the nearest few.

## Colours of clothes (written 2026-12-25, not yet seen in the game)

Nearly every outfit's picture shows the same blue shirt over the same jeans, so a full square looked like a company outing.

- **`data/characters/dyes.ron`** lists, for each kind of outfit, the colours its top and its legs come in. Everybody who did not
  choose their clothes (the town, the crew, crowds) is dealt one of each by who they are, so they wear the same every time they
  are met (`crates/humanity-animation/src/dyes.rs`). Players wear what they chose, as it was made.
- **Nobody's cloth has the colour of their own skin** (`apart_from_skin`, 2027-01-01: a woman in a tan skirt looked undressed from
  behind). A dye is dealt only if it is 16 or more from the wearer's skin, as the eye tells colours apart (CIE Lab, light and dark
  counted half), otherwise another is drawn from the list. Asked are the cloth, the mean of a striped cloth's two colours, which is
  what stripes are from afar, and the shirt under overalls; as made or dyed; not hats and shoes. What a player chose is left
  as they chose it.
- **A dye is worked out in the shader** (`dyed` in `pbr/90-fragment-main.wgsl`): the garment keeps its one picture, and with it
  its seams, its wear and its weave. What has the cloth's own hue takes the dye; what has another, or is far lighter, is trim
  and takes the trim's. A trim close to the shirt's colour hides the badge on it. A striped picture goes from one colour to the
  other by how light it is.
- **Top and legs are two parts.** When a garment is read, its pieces of cloth are sorted by whether their middle lies above or
  below the outfit's own (`legs_last` in `look.rs`). Overalls are one piece and count as the top.
- **Who wears what** stays in `characters.ron`: skirts, overalls, jackets and a few hats are dealt too, and `hatless` names
  the hairstyles no hat goes over.
- **What it costs:** no texture and no picture of its own, one more part to draw for each outfit with legs.

**Shirts down to the waistband** (built 2026-12-26). MakeHuman's sports top ends at the ribs, and two
of its shirts only just meet their trousers: a raised arm bared the undersuit. `crates/humanity-animation/src/cuts.rs` lengthens
such a top while it reads it: rows of new points hang from its hem to 6 cm below the waistband, each outside the body and the
trousers there. They are bound to the body as the rest is, so they follow every slider, and take over the waistband's bones
on the way down, so that raised arms do not pull them up. The cloth goes on by mirroring its own picture, and its sewn edge moves
to the new end. The numbers are in `data/characters/cuts.ron`, which also names the outfits that exist a second time as they were
made: the cropped sports top is one somebody picks.

**Shirts and trousers apart** (written 2026-12-31, not seen in the game yet; the operator, 2026-12-29, of looks that were only a colour:
"work boots shows bare feet"). Ten of MakeHuman's twelve outfits are two pieces of cloth in one file. Each is now three garments: the
whole, its top (`<id>:top`) and its trousers, shorts or skirt (`<id>:legs`), cut out as the files are read (`Garment::split`), with the
same picture. A look names one in `cosmetics.csv`, or one for each body with a `/` between, and its cloth is dyed in the look's own
colour (`cosmetics::piece_colour`): three T-shirts, a work jacket, jeans, work trousers and khakis have a shape for it. In
`CharacterLibrary::dress_for` trousers chosen by themselves, or none, take the place of the outfit's; a top by itself comes with its
outfit's own until others are chosen; none go over overalls; and where the chest or the hips would stay open the suit is worn under it.
A half draws a run of its outfit's points (`half_of`), so whoever keeps the outfit on the graphics card has both halves without more.

**Looking down at oneself** (built 2026-12-26). One's own eyes stay where they are with the head held straight and go along with
the chest, not with the nod of the drawn head (`interact::first_person_eye`). With the nod they sank to 10 cm above the chest,
where the camera begins to draw, and one's own shirt was in rags.

**Your ghost** (built 2026-12-26): your own body, dressed as you are, while you are outside it, for
astral projection and the film of the arrival. It is nearly clear where you look straight at it and brightens to a soft rim, with
veils drifting inside, a little light past the skin and sparks that come off it. Its look and its hands are
`data/characters/ghost.ron`; `crates/humanity-animation/src/ghost.rs` places the hands, `src/engine/ghost.rs` keeps the sparks,
`src/renderer/ghost_pass.rs` with `assets/shaders/ghost.wgsl` draws it.

- **Everything is counted from its eyes, and its eyes from the camera.** 55 km out the ship's own metres come in steps of 4 mm in
  the numbers a card works with, and hands kept in them would tremble. Sparks fall behind by the flight's `way` and
  `pace` (0 to 1), never by its true speed.
- **Everything that leaves its skin leaves from the same points** (`src/engine/ghost_skin.rs`; the operator, 2026-12-26: "Let's
  have all the skin surface be the emitters"): a thousand spots of skin and clothes, chosen once for the mesh one has, as far
  from each other as they can be, and stood with it every frame. Each says where it is, which way is out, how fast its bones
  move it, and how much of the ghost is there (from its own eyes only its hands and forearms are). The sparks here and the star
  smoke both read them, `state.ghost.skin`.
- **One skin is drawn, not every layer.** Its depth goes first and its light after it, last of all in the frame, so the smoke
  behind it shows through and never covers the hands.
- **From its own eyes one sees two hands and the forearms**, which fade before the elbow. The whole arm is moved to where the
  file says the wrist is, with no reaching from the shoulder, so tall and short people hold their hands alike.
- **The hands follow a flight's marks by name** (`enter`, `touch`, `sink`), so the same marks and the same second always give the
  same hands. Whoever flies a ghost sets `state.ghost.told` (`Told`) each frame; whatever belongs to it reads `state.ghost.seen`.
- To look at it without a flight: the showcase's `{"ghost":"enter=0,touch=4@5.2"}`, with `ghost_away` (metres ahead of the camera)
  and `ghost_glass` (a pane before its hands); `{"ghost":"off"}` takes it away.

What the ghost costs (2026-12-26, 2560x1440, one reading each): its own pass 0.03 ms, its star smoke's two 1.6 ms; the whole
picture took 79.4 ms with both and 68.4 ms without. Where the other 9 ms go is not known yet.

Limits: patterns are only the stripes the pictures have; there is no dress among the garments, only a skirt and a blouse; and a
player cannot choose a dye yet.

## What the first plan had wrong

Checked against the code 2026-12-24:

- It put the recipe in a folder of its own beside `data/characters/`. `data/characters/bodies/` already means the body meshes, and the game already
  watches `data/characters/` for changes, so recipes are in `data/characters/recipes/`.
- It said there was one muscle slider for the whole body. There were eight more for parts of it, both sides at once.
- It had the sliders on the Avatar page. They are on the character page, which Avatar opens.
- It had each muscle move the skin out along the surface. For people that is only the fallback (above).

## Rungs

0. **Say what is weak, first.** Pictures from close, 2 m and 10 m, by day and by lamplight, and the missing cues ranked.
   Done: the ranking and what is fixed of it are above.
1. **The recipe and the muscles of a person.** Built, above.
2. **Muscles that work.** The arms of a strong person also have to hang farther out: today they press into the chest's side.
   Muscles shorten and bulge as the joint bends (a corrective for each muscle from the joint's
   angle, not a simulation). The strands already say where each muscle starts and ends. Simplified mode: off.
3. **One creature from a recipe.** Spine, legs, neck, head, tail; the skin made from it; legs that place themselves.
   Start with a real animal of `data/creatures.csv` from its real skeleton's proportions, beside a picture of it. Then
   the box figures go, one after the other. The recipe gains bones of its own here; a person's are the humanoid skeleton.
4. **Endless creatures.** The alien families' parts fill the recipe by seed. New parts beat new seeds: count what people
   notice.
5. **The maker.** Pull a bone, grow a muscle, add a pair of legs, watch it walk; a build code shares it. Limits say why
   ("these legs cannot carry that weight").
6. **Far away.** The same recipe cut coarser, for crowds.

**People in pictures** (planned): poses as data, one row a pose, read again when saved; photo mode's "Add a person"
(who, which pose, where), gone when it closes; the picture tool's views naming people the same way.

## Rules that must stay true

- Nothing is worked out each frame that can be worked out once when the body changes. Reuse obeys the off switch.
- Sent to others: only the changed numbers, clamped by the relay.
- Nobody barer than in a swimsuit, in the game, a picture or a test, but for the smooth clay study, adults only ("The bare form"); a child in ordinary clothes. The suit is under every outfit.
- Works without any AI. No download is needed.
- Made-up people only: never a real person's face or name.
- Children, when they come: only ordinary clothed figures, with no body sliders beyond age and height.
- No code from Spore or another game, published descriptions only. Anny (NAVER, Apache 2.0) covers all ages, but its
  package may fetch assets with other terms: read them and write a dated finding before using anything from it.

## Sources

- Xiao and others, Characterising the variations in ethnic skin colours: a new calibrated data base for human skin (Skin
  Research and Technology, 2017), table 2: https://eprints.whiterose.ac.uk/id/eprint/100718/
- Lu and others, The International Skin Spectra Archive (ISSA): a multicultural human skin phenotype and colour spectra
  collection (Scientific Data 12:487, 2025), table 1 and figure 2, CC BY 4.0: https://doi.org/10.1038/s41597-025-04857-5
- Müller and Chentanez, Wrinkle Meshes (Symposium on Computer Animation, 2010)
- Gordon and others, 2012 Anthropometric Survey of U.S. Army Personnel (ANSUR II, NATICK/TR-15/007): the means of hands, feet, head and
  girths: https://www.openlab.psu.edu/ansur2/
- McIlroy and Maki, Preferred placement of the feet during quiet stance (Clinical Biomechanics, 1997; its abstract):
  17 cm between the heels, 14 degrees between the feet
- Chris Hecker, My Liner Notes for Spore: https://www.chrishecker.com/My_Liner_Notes_for_Spore
- Hecker and others, Real-time Motion Retargeting to Highly Varied User-Created Morphologies (SIGGRAPH 2008):
  https://chrishecker.com/Real-time_Motion_Retargeting_to_Highly_Varied_User-Created_Morphologies
- Outside-In Anatomy Based Character Rigging (SCA 2005): https://dgp.toronto.edu/~patrick/papers/anatomySca2005/index.html
- Abdrashitov and others, Interactive Modelling of Volumetric Musculoskeletal Anatomy (2021): https://arxiv.org/pdf/2106.05161
- Anny: https://arxiv.org/abs/2511.03589
- Mechanical counterpressure suits: https://en.wikipedia.org/wiki/Mechanical_counterpressure_suit,
  https://news.mit.edu/2014/second-skin-spacesuits-0918, and NASA CR-1892 (the lines along which skin does not stretch)
