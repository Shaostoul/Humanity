# Changing Characters in HumanityOS

<!-- planned files: data/characters/bodies/mine.ron -->
> **Checked against the code 2026-12-16:** the file list of `data/characters/`, the cosmetics
> header, the walking-pace rows of `game.csv`, the log line and the code locations named at the end. **2026-12-26:** how
> the look editor and the wardrobe open, `poses.ron` (`crates/humanity-animation/src/poses.rs`) and what clothes are made of.

This guide shows what you can change about the people in the game, from your own character's look
to new clothes in the wardrobe and how fast everyone walks. You do not need any programming
experience.

Most of it needs no files at all, so start there.

## What a character is made of

As of 2026-12-11, the people in the game are full human bodies made from the open-source MakeHuman
models (released under CC0, free for anyone to use): a woman's and a man's body, each reshaped by
sliders, with garments, hairstyles and animations fitted to the shape. If the character files cannot
be read, plain box figures stand in.

How the bodies, clothes and movement work, and what is still to come, is in
[Character animation](https://github.com/Shaostoul/Humanity/blob/main/docs/design/character-animation.md) (section 16, "the look", covers the
clothes and sliders). How your characters relate to your saves and to servers is in
[Play characters](https://github.com/Shaostoul/Humanity/blob/main/docs/design/play-characters.md).

## Changing your own character: no files needed

Your character's look is part of the character, saved with it, and changed inside the game:

- **Edit look.** On the Avatar page (the icon above Game) press **New character or look**; the list of characters has an
  **Edit look** button. Its four corners each open a panel. **Face**: **Start from somebody** shows made-up people to start
  from, one or up to four mixed like a family; then the eye color and the face details. **Body**: which body, the height, the
  skin, the build and proportions, a slider for each muscle. **Clothes**: what you wear and how tight the space suit sits.
  **Hair**: its color, the hairstyle (eight of them with their own sliders for length, curl, fullness, frizz, parting and hairline), brows and lashes. Which
  corner holds what is the file `characters/edit_look.ron`, which says at its top how to change it.
- **The mirror.** In your home, walk up to the mirror over the basin and press E: the same look editor opens. (In a home
  with a bedroom, the standing mirror there does the same.)
- **The wardrobe.** Walk up to the wardrobe in your home and press E: it lists every piece of clothing for
  each body slot (head, chest, legs, feet, hands, back), the color of the space suit under your clothes, and armor for the space suit's mounts. Pick
  one to wear it, or **None** to go back to your default clothes. **Whole sets**, above the slots, puts on everything of a set at
  once: **Sealed suit** is the space suit's helmet, gloves and boots, worn without a top and trousers.

Everything below is for changing what the game *offers*: new clothes in the wardrobe, the default
looks of people who have none of their own, and how fast people move.

## What you need for the files

1. **A text editor.** Notepad works. Do not use Word or another word processor.
2. **Your data folder.** Settings > Data shows its path on the line **Game data (modding)**.
   [Modding basics](/library#modding-basics) explains the data folder, when changes show up, and how to
   undo them.

| What you want to change | File | When the change shows |
|---|---|---|
| Clothes in the wardrobe | `cosmetics/cosmetics.csv` | Restart |
| Whole sets, put on with one press | `cosmetics/sets.csv` | Restart |
| How fast people walk, run and crouch | `game.csv` | As soon as you save |
| The default looks of people without a look of their own | `characters/characters.ron` | As soon as you save |
| Bodies, sliders, animations | other files in `characters/` | As soon as you save (advanced) |

## Adding clothes to the wardrobe: `cosmetics/cosmetics.csv`

The header line names nine columns:

```
id,name,slot,r,g,b,description,model,covers
```

| Column | What it means |
|---|---|
| `id` | The piece's internal name. Lowercase, underscores, no spaces. |
| `name` | What the wardrobe shows. |
| `slot` | Where it is worn: `head`, `chest`, `legs`, `feet`, `hands` or `back` (the slots in `inventory/equipment_slots.json`), or one of the space suit's mounts for armor in `characters/layers.ron`. |
| `r`, `g`, `b` | Its colour: red, green and blue, each from 0 to 1. |
| `description` | A short sentence. |
| `model` | Optional. The id of a modelled garment in `characters/garments.ron` or in one of the files of our own beside it (`helmets.ron`, `gloves_boots.ron`, `hats.ron`, `packs.ron`, `coats.ron`, `dresses.ron`, `knits.ron`, `skirts.ron`, `swimwear.ron`), or of a plate in `characters/layers.ron`. `:top` or `:legs` behind an outfit's id is that half of it by itself. With a `/` between two ids, each body wears the one made for it. Leave it out for a plain painted piece. |
| `covers` | Optional, only with a `model`: the parts of the body the garment hides, joined by `;` (for example `neck;torso;hips`), so skin never shows through it. |

There are three kinds of clothing:

- **Half of an outfit in a colour of your own** (a `model` with `:top` or `:legs`), like the shipped Red Tee
  (`female_casualsuit02:top/male_casualsuit06:top`) and Jeans (`female_casualsuit01:legs/male_casualsuit06:legs`): most
  outfits are a top and trousers, shorts or a skirt, and each half can be worn with any other. Its cloth is dyed in the
  `r`, `g`, `b` you give. This is the kind you can make with nothing but this file: copy the Red Tee's line, give it a new
  `id`, `name` and colour.
- **A painted piece** (no `model`): no garment is drawn; the body's own clothing area for that slot is painted in the
  piece's colour. The wardrobe does not offer these, because a painted foot is no boot.
- **A modelled garment** (with a `model`), like the MakeHuman outfits: a real fitted garment is
  drawn, in the colours of its own texture, so the `r`, `g`, `b` numbers do not change it (they are
  used only when the box figures stand in). Every garment there is was made by a converter: most clothes from MakeHuman, and
  the suit's helmet, gloves and boots, the hats, the backpack, the lab coat, the wool sweater and the pleated skirt by scripts of our own. So a new garment needs a new 3D model run through
  one, not a line in this file
  ([Character animation](https://github.com/Shaostoul/Humanity/blob/main/docs/design/character-animation.md), section 16).

### Worked example: a rust-coloured tee

1. **Open `cosmetics/cosmetics.csv`** with Notepad.
2. **Add this line at the end:**
   ```
   rust_tee,Rust Tee,chest,0.55,0.20,0.08,A rust-orange t-shirt
   ```
   Seven values: a painted piece needs no `model` or `covers`, the same as the shipped Red Tee line.
3. **Save, and restart the game.** The wardrobe reads this file once, when the 3D world first opens.
4. Go into the world (**Continue** on the Game page), walk to the Dressing Room, press E, and under **Chest** pick **Rust Tee**.

About the colours: the numbers are *linear* light, not the 0 to 255 of a paint program, so a number
looks lighter on screen than you might expect. A middle grey is about 0.2, not 0.5. Copying the
numbers of a shipped piece close to the colour you want and adjusting from there is the easy way.

### Things to know about this file

- **It is read more simply than the other files.** The game skips the first line (the header) and
  blank lines, and reads each line by position, so **keep the columns in order**, put no commas in
  the description, and do not add `#` comment lines: the game does not know them as comments, and
  one with enough commas in it would turn up in the wardrobe.
- **A colour that is not a number** becomes a middle grey (0.5) instead of an error.
- **There is no built-in copy.** If the file is missing, the wardrobe is simply empty, and
  Settings > Data does not mention it. Keep a copy of the original before you edit.
- **Everyone can wear everything.** The wardrobe lists every piece for every character; there is no
  owning or buying clothes yet.

### Whole sets: `cosmetics/sets.csv`

Each line is one button under **Whole sets**. The shipped one:

```
id,looks
sealed_suit,head=suit_helmet;chest=;legs=;hands=suit_gloves;feet=suit_boots
```

`looks` names the slots the set is about, with a `;` between them, and for each the id of a piece in `cosmetics.csv`. Nothing after
the `=` leaves that slot bare. A slot you do not name stays as it is, and so does a real thing you wear or hold. The button's name
is the words `characters.set_<id>` in `i18n/en.json`. Try it: add `gardener,head=cap;chest=green_tee;hands=work_gloves` and those
words, and restart.

## How fast people move: `game.csv`

The walking speeds are rows of `game.csv`, one set per **Walking pace** level in Settings > Gameplay
(Realistic, Brisk and Simplified; Simplified is the default):

```
walk_speed_simplified_mps,5.0,...
run_speed_simplified_mps,9.5,...
crouch_speed_simplified_mps,1.6,...
```

The second value on each line is the speed in metres per second: walking, running (holding Shift)
and crouching (holding C). Change the number, save, and the game uses it **at once**, without a
restart. Running is never slower than walking and crouching never faster, whatever you write. The
animations follow on their own: the body plays its walk at the speed it really moves.

On a multiplayer server the server checks how fast people move on foot (by its own setting, in
`ship/shared_world.ron` on the server), and stands someone who went faster back where it last
accepted them. In your own game the speeds are yours to set.

## Default looks: `characters/characters.ron`

This file says what people look like when they have no look of their own, in its `wearers` section.
There are three kinds of wearer:

- `"player"`: you. Your look editor sets your body, colours and shape, so from this entry only the
  `dress` lists matter: the hairstyle, brows, lashes and outfit a character wears where their look
  does not choose one (a new character, or **None** in the wardrobe).
- `"crew"`: the ship's crew members. The server runs them, so you meet them while connected to
  one.
- `"other"`: anyone else: the people of the town square who are not at work (when they come and what for is
  `crowd/town_day.ron`, see [Tuning numbers](/library#tuning-numbers)), and the crowds the developers test with.

Each entry has:

| Part | What it does |
|---|---|
| `bodies` | Which bodies (`"female"`, `"male"`) people of this kind are drawn with. |
| `skin`, `hair`, `eyes` | Colours, `(red, green, blue)`, linear like the wardrobe's. |
| `clothes` | Each slot's colour when nothing is worn there: `Skin`, `Hair` or `Rgb(r, g, b)`. For `chest` it is the colour of the space suit everybody wears underneath. `Skin` for `feet` is barefoot, toes and all. |
| `shape` | How varied their bodies are: each slider's range from 0 to 1, for example `"muscle": (0.3, 0.75)`. Each person gets a value inside it that stays theirs. |
| `height` | The height range, where 1.0 is the body's own height: `Some((0.94, 1.06))`. |
| `complexions` | By ancestry (a slider of `shape`), a list of skin, hair and eye colours. Each person gets one from the list of the ancestry that counts most in them; `often: 3` on a row has it picked three times as often as a row without (1). Without it, everyone has `skin`, `hair` and `eyes`. |
| `dress` | By body, lists of hairstyles, brows, lashes (garment ids from `garments.ron`), the ages of their skin (`"young"`, `"middle"`, `"old"`; an empty list is one plain colour) and outfit pieces per slot (ids from `cosmetics.csv`). Each person gets one from each list that stays theirs. What stands in a list twice is worn twice as often, and `"none"` is nothing there. `hatless` names the hairstyles no hat goes over. |

Beside `wearers` stands `face`: how often people near you blink, how far their eyes wander, how often
they meet yours and how much they then smile. `meets: 0.0` and nobody ever looks at you;
`blink_every_s: 1.0` and everybody is nervous.

`tiers` says how finely people are drawn by how far off they are. `near_cap` is how many of those nearest to you are drawn one
by one, with their own folds, single hairs and eyes. More of them reach farther into a crowd, and each takes about 4 MB of video
memory. If you ask for more than your graphics card can draw, the game draws what it can and says so in `game.log`.

People you can hardly see cost less, and three more numbers of `tiers` say how much. `seldom` is two pairs: under what share of
the picture's height somebody is moved less often, and how many seconds pass from one movement to the next. `unseen_wait_s` is the
same for whoever is out of your sight. `simpler_m` says how far off the true shape, in metres, the two simpler figures may be;
each is used once nobody could see it. Make the last number of each `seldom` pair 0.5 and watch people far off walk in jerks.

Save, and the game reads every file in `characters/` again at once. So a change shows while you
watch, which makes this a good file to experiment with.

**If you break it,** for example a missing bracket or comma, there is no built-in copy to fall back
on: every person turns into a box figure until the file reads again. A message on the
screen names the file, the line and what is wrong with it, and Settings > Data lists it for as long
as it does not read. Fix the file and save, and the people come back. The game's log, `game.log`,
says the same in a line starting `Characters: the character data did not load`; it is in
`%APPDATA%\HumanityOS\logs`, or in the `logs` folder beside the game if you keep the game in one
folder.

## Change the body

You can add a body of your own, made from one of ours, with any 3D program (Blender is free) and any paint program. Clothes, hair and movement
go on fitting, because they hold on to the body's points by their numbers. Only you see it.

1. In `data/characters/characters.ron`, add a line to `bodies`:

```ron
    bodies: {
        "mine": "mine",
        "female": "makehuman_female",
        "male": "makehuman_male",
    },
```

2. Make a new text file, `data/characters/bodies/mine.ron`:

```ron
(
    id: "mine",
    like: "female",
    points: Some("mine.obj"),
    skin: Some("mine.png"),
)
```

3. Save both while the game runs. It sees that `mine.obj` is not there yet and writes it beside your file, in the shape of the body it is
   `like`. `mine.png`, the skin, is written the first time you wear the body.
4. In the game, open your character, then **Edit look**, and choose **mine** beside **Body**.
5. Open `mine.obj` in your 3D program, move its points, and export over the same file. The body changes in the game when you save.
   In Blender: **File > Import > Wavefront (.obj)**, change it in Edit or Sculpt Mode, then **File > Export > Wavefront (.obj)**.
6. Paint on `mine.png` in any paint program and save. Any size will do.

Good to know:

- **Move points, but do not add, delete or join any.** The game counts them: 13,380. In Sculpt Mode, leave Dyntopo and Remesh off.
- **Leave out `points` or `skin`** if you only want to change the other.
- **Bones follow.** Longer legs walk with longer steps. Your sliders in Edit look still work on top.
- **If something is wrong, you keep the body yours is `like`,** and the game's log says what it is.
- **The Body colors in Edit look still tint your picture,** as they do ours.
- **`nothing_on`** in `characters.ron` says what your own figure has on with everything off: `Swimwear`, or `Skin` for the model as it is.
- **A body with the size or the proportions of a child always wears ordinary clothes.** This is a rule of ours and no setting.

### What others see

The body yours is `like`, with your sliders, colors and clothes. Nothing of your files is sent, not even their names.

## Advanced: the other files in `characters/`

These are real data you can edit, but they need care, and they are described in
[Character animation](https://github.com/Shaostoul/Humanity/blob/main/docs/design/character-animation.md), section 9 ("Data files and where the code
lives") and the "Built" sections after it:

- `bodies/*.ron`: each body's painted areas (which part takes the skin colour, the hair colour, a
  clothing slot's colour) and its shape sliders. A slider's words are `characters.shape_<id>` in
  `i18n/en.json`.
- `recipes/person.ron`: where each muscle lies on the bones, and how the skin over it moves with its slider in the
  look editor. The notes at its top explain every number. A muscle you add needs its words,
  `characters.muscle_<id>` and `characters.muscle_<id>_hint`, in `i18n/en.json`. In a shared world others see only
  the muscles the game came with. More: [Bodies from bones and muscles](https://github.com/Shaostoul/Humanity/blob/main/docs/design/bodies-from-bones.md).
- `layers.ron`: what is worn in layers. How far the space suit's slider goes, the places on it for armor, and each plate:
  its size, its outline and its materials with their thicknesses. The notes at its top explain every number. Try it: change
  a plate's outline or give it another material, save, and look at yourself. A new plate also needs a line in
  `cosmetics/cosmetics.csv` with its mount as the `slot` and its id as the `model`.
- `cloth.ron`: how clothes swing: how far from the skin they must stand to move by themselves, how far they may go, how fast
  they come back and how much the air holds them. `moves` in `hair.ron` is the same for hair.
- `ghost.ron`: your see-through body while you are outside yours: its colour, its rim of light, its sparks, and where its hands go at each moment of a flight.
- `finer.ron`: how smooth the bare body is. Each `passes` splits every triangle in four and rounds it, like Blender's
  Subdivision Surface; `regions` says where, and `most_points` how much one person may cost. `passes: 0` is the body as made.
- `cuts.ron`: how long shirts are. A top that ends above the trousers' waistband is lengthened to so many centimetres below it.
  `as_made` lists outfits that also come short, as they were made.
- `dyes.ron`: the colours clothes come in, written as web pages write them (`"#c4622d"`). People who did not choose their clothes
  are dealt one for the top and one for the legs. Try it: put a colour of yours into `tops` three times, save, and look round
  the square. Nobody is dealt a colour close to their own skin; `apart_from_skin` says how close is too close. `under` is
  the space suit's colour under clothes, for whoever has not picked one. The notes at its top explain the rest.
- `hair.ron`: the hairstyles grown from a recipe. A style is one line: how long the hair is on top, at the sides and at the
  nape, how curly it is from 0 (straight) to 1 (tight coils), a parting, a fringe, the locks long hair falls in, and how far past the hairline short hair may hang
  before it is trimmed (`past_mm`). The notes at its top explain every number. Try it: change `curl` in the bob's line from 0.05 to 0.6, save, and look at somebody who wears it. A new style is
  a copied line with an id of its own, and its name as `characters.garment_<id>` in `i18n/en.json`. In a shared world others
  see only the styles the game came with.
- `faces.ron`: the people the look editor offers to start from. The notes at its top explain every value. To add somebody, copy
  a row and give it an id nobody has; to make a picture for the wall, save one as `faces/<id>.jpg` (320 by 400 dots). A new
  place needs its name as `characters.place_<id>` in `i18n/en.json`. Please make people up: never copy a real person's face
  without their word.
- `clips.ron`: the animations. A row can also open its fingers toward another's (`hands`), and straighten its back: `stoop` says how much
  of the stoop it was recorded with stays, from 0 (none) to 1 (all).
- `standing.ron`: how people stand when they do nothing: where their feet are, which leg carries them, how they breathe, and
  the ways to stand (arms folded, a hand on the hip, talking with small gestures, and more). Try it: change `often` of
  `arms_folded` from 1.5 to 100, save, and nearly everybody folds their arms. A new way is a copied row with an `id` of its
  own. The notes at its top explain every number.
- `poses.ron`: how the people you add in photo mode stand (P in the world, then **Add a person**). A pose starts from a
  movement held still, or from standing straight, and says how the back bends, which way each arm and leg points and what
  the hands do. Every direction is the person's own: (to their left, up, ahead), so (0, 1, 0) is straight up. The notes at
  its top explain every line.
  Try it: open photo mode and add somebody who waves. In the `wave` row, change `"rightLowerArm": (-0.25, 1.0, 0.2)` to
  `(-0.8, 1.0, 0.2)` and save: their forearm leans farther out at once. A pose of your own is a copied row with an
  `id` of its own, and it is in photo mode's list by that name, `walk_on_the_moon` as "walk on the moon". If a row has a
  mistake in it, photo mode says that nobody can be added, and the game's log names the row.
- `locomotion.ron`, `interactions.ron`, `grips.ron`: how walking blends
  between them, how hands meet the things you use and hold.
- `role_maps/`, `skeletons/`, `joint_maps/`: how an animation made for one skeleton plays on
  another.

How skin, cloth, leather and eyes take the light is in another folder, `materials/surface_finishes.ron`. Try it: in the
`"cotton"` line change `shine: 0.04` to `shine: 0.3`, save, and everybody's cotton clothes shine along their edges. Its
line `garments` says what each kind of clothing is made of (`"Clothes": "cotton"`, `"Hat": "felt"`); a change to that one
is sure to show after a restart.

**Do not edit `garments.ron`, `helmets.ron`, `gloves_boots.ron`, `details.ron`, `skins.ron`, `suit.ron` or `garment_packs.ron`.** All are written by
converters (`scripts/gen-makehuman-look.js`, `scripts/gen-makehuman-skins.js`, and `scripts/gen-suit.js` for the space suit
everybody wears, from MakeHuman's data; `scripts/gen-helmet.js` and `scripts/gen-gloves-boots.js` for what closes it), say so on their first line, and are replaced whenever it runs again. `garment_packs.ron` is the list of optional sharper garment
textures offered in Settings > Graphics > Garment textures; it is built into the app, so editing the
copy in your data folder changes nothing.

`body_layers.csv` and `body_regions.csv` are the plan for where things are worn (layers from the
skin outward, and every place on a body that takes something). No code reads them yet: today's
wardrobe uses the slots in `inventory/equipment_slots.json`. They are described in
[Loadouts](https://github.com/Shaostoul/Humanity/blob/main/docs/design/loadouts.md).

## What you cannot change by file yet

- **New garments, or a hairstyle the recipe cannot describe:** each needs a 3D model brought in through the
  converter.
- **What equipment does** (armour, tools in your hand) belongs to items, not looks: see
  [Adding an Item](/library#items) and its part on `equipment.csv`.
- **Your character's look** is saved with the character, not in a data file: change it in the game.

## For the curious

The character files are read by `CharacterLibrary::load` in
`crates/humanity-animation/src/library.rs` (which also holds the `Wearer` entry and how a person's
dress is chosen); the game reads them again when a file under `characters/` is saved
(`src/engine/hot_reload_gates.rs`). The wardrobe's file is read by `load_cosmetics` in
`crates/humanity-core/src/cosmetics.rs`; the walking pace by `src/engine/walk_pace.rs`. The crate's
own card is [humanity-animation](https://github.com/Shaostoul/Humanity/blob/main/docs/crates/humanity-animation.md).
