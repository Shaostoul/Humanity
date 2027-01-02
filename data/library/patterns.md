# Patterns on cloth

**Checked against the code 2027-01-01.** Read [modding-basics.md](/library#modding-basics) first if you have not edited a game file before.

Swimwear is made of a *pattern*: stripes, waves, scales, leaves, a star chart, brush strokes, tiles, plain cloth or the fleet's sports kit.
Each is one small text file in `data/patterns/`. Change a number, save, and the cloth on your character changes while the game runs.

## Without any file: Edit look

Open your character, then **Edit look**, and take everything off. In the row **Swimwear**:

- click one of the small pictures to wear that pattern, or press **Surprise me** for a pattern and colors that go together;
- click a color under them to change it;
- pull **Size of the pattern** and **Turn the pattern**.

The small pictures show each pattern as you wore it last, so you can go back to one. **Undo** takes a whole surprise back at once.

## Make your own

1. Copy `data/patterns/stripes.ron` to a new name in the same folder, say `picnic.ron`. Small letters, figures and `_` only.
2. Change it. This one is a picnic blanket:

```ron
(
    suits: [Cloth],
    palette: ["#f4efe2", "#b8322a"],
    ground: (color: "1", rough: 0.6),
    layers: [
        (kind: Bands, size_m: 0.020, every_m: 0.040, amount: 0.55, colors: ["2"]),
        (kind: Bands, turn: 90.0, size_m: 0.020, every_m: 0.040, amount: 0.55, colors: ["2"]),
    ],
)
```

3. Save. It is in the row **Swimwear** the next time you open Edit look.

`palette` lists the colors a wearer can change. `ground` is the cloth itself. Each layer lies over the one before it. A color is the number of
one in the palette ("1" is the first) or a fixed one like `"#b8322a"`. Lengths are metres: `0.020` is two centimetres.

| `kind` | What it lays | What is its own |
| --- | --- | --- |
| `Bands` | stripes | `every_m`: from one to the next. Or `at_m`: the places of single ones, measured `from: Front`, `Side` or `Hem`. `wave_m: (long, high)` makes waves |
| `Scales` | rows of round scales | `line`: their edge |
| `Leaves` | fallen leaves | `share`: how many are there; `line`: their ribs |
| `Stars` | stars, some joined by lines | `line`: the lines |
| `Brush` | strokes of a dry brush | `long`: how long one is, in widths |
| `Cells` | tiles, pebbles, cracked glaze | `loose`: how irregular; `line`: the joint between them |
| `Points` | dots | `radius`, `share` |
| `Wash` | colors running into each other | `way: Up` or `Across` |
| `Mark` | words or a sign at one place | `words: "..."` or `sign: "life_star"`, and `place_m: (to the left, over the floor)` |

Every layer also has `size_m` (how large its pieces are), `colors`, `amount` (0 to 1, how strongly it is laid on) and `turn` (degrees).
`data/art/sewn_letters.ron` has the letters and `data/art/signs.ron` the signs; add to both as you like.

If a file has a mistake, the game's log says which layer and what is wrong, and you go on wearing what you had.

## Who sees it

A pattern that came with the game is seen by everybody: only its name, size, turn, number and colors are sent, and each computer paints the
cloth itself. **A pattern you made stays on your computer.** Others see you in plain cloth of its first color. To share one, give away the
file: [Sharing a mod](/library#sharing-a-mod).

Please draw your own: no sign, letters or uniform of a real service, club or maker. And a pattern that belongs to a people waits for somebody
from there.
