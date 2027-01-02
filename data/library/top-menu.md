# Changing the top menu

**Checked against the code 2026-12-23** (the tabs of pages that share a button, `developer` and the step by step, 2026-12-26): `src/gui/navigation.rs` (the reader and its rules),
`src/gui/pages/menu/corners.rs` (the four corners), `src/engine/hot_reload_gates.rs` (the live
reload), `scripts/gen-navigation.js` (the website's copy), and `data/gui/navigation.json` as shipped.

The buttons along the top of the HumanityOS desktop app, and the Menu page that lists every page,
are drawn from one text file. You can reorder them, move a page to another section, or change a
timing, and see the change the moment you save. This guide shows how, and says which changes
need more than the file.

If you have never changed one of the app's files before, read
[Modding basics](/library#modding-basics) first: it explains where your data folder is and how to edit
a file safely.

## What is the top menu?

The app sorts its pages into ten sections, called categories in the file: Life, Stuff, Chat,
Humanity, Apps, Library, Game, Dev, Cheats and Settings. Each category is a page of its own, and
most hold other pages (their items): Apps holds Notes, Calendar, Calculator, Music and Websites, for
example. Cheats holds none: its page is the whole category.

On a computer the top bar shows them as **two rows**: the categories along the top, and under them
the pages of the category you are in. You can switch to the one-row bar a phone uses (Back,
Forward, the **Menu** button and the path of where you are) on the **Theme** page, **Menu and
corners**, under **Top bar**; the Menu page has the same choice under **How buttons show**. Both bars, and the Menu
page's list of every page, come from the same file.

**The four corners** are a third choice under **Top bar**, on a computer (the website starts with
them; a phone keeps the one-row bar, with each realm's colour and a Menu that opens on four big
buttons, one for each realm): Life, System, Game and
Chat, each in a corner of the window in its own colour, with the clock, Back and Forward beside
Life (no Menu button and no path there: the lit corner already says where you are). The corner itself
opens the part's own page: Life opens your Profile, System Settings and Game Avatar; Chat opens the
chat in a box over the page you are on. The part's pages stand as icons in a column along the side of the window, down from a top
corner and up from a bottom one. Resting the pointer on an icon shows its name and what it is for
(**Theme**, **Menu and corners**, **How the buttons show** can keep the names in view). Pages that belong
together share one icon, and slanted tabs in the top bar, right of Back and Forward, go between them:
Planner holds Tasks, Calendar and Notes (in a narrow window, and on a phone, they are a row under the
bar). Beside System, from the right: the yellow WIP badge, how large everything is ("100%"), the language
in short ("EN"), and the bell, which is yellow while a notice waits, with a number above it for notices from
people and one below it for the game's. System's column ends with More, which opens
the list of its pages, ending with Help and How buttons show, and a question mark, which shows the name of every button
on the screen at once (so does the ? key). Beside Game a button with a door goes straight into the world; on the website
it is **Download**. Which part and group each page sits
in, which page each corner opens, the order of the icons and how tall they stand (`icon_height`)
come from the same file too, under `realms` (below). The size, the language and the bell do not: they are
always there. The sizes the size button offers are in the file, under `sizes`.

## Where the file lives

`gui/navigation.json` in your data folder. A copy is also built into the app, used when your
file cannot be read.

The file starts with a `_comment` that explains every field. The parts:

| Part | What it holds |
|---|---|
| `categories` | The ten categories, in the order they are drawn, each with its `items` (none is fine). |
| `outside` | Pages a person can reach that the rows leave out (the world itself, the title screen, the Menu page), each with `why`. |
| `timings` | How long the pointer rests on another category before its pages are previewed, and how long the preview stays, in milliseconds. |
| `breadcrumb` | The one-row bar's path: which category the H button opens (`home`), and the characters you can choose between the levels (`separators`). |
| `sizes` | The sizes the size button's panel offers (`offered`), in percent: one to six of them, the smallest first, each from 100 to 200. |
| `menu` | The Menu page's chapters after the categories (Help, How buttons show), which corner's list each closes (`realm`), and how many columns its title area uses. |
| `realms` | The four corners: each part's words, picture, colour, corner and groups, and which pages each group holds. |
| `today_row` | What the **website's** single row shows. The desktop app does not draw it. |

One entry looks like this:

```json
{ "id": "calculator", "label": "nav.calculator", "hint": "nav.calculator_hint", "icon": "grid", "page": "calculator", "web": "/calculator" }
```

- `id`: the entry's name in this file, unique.
- `label` and `hint`: not words, but **keys** that name words in `i18n/en.json` (the button's
  name, and what it says when you rest the pointer on it). See [Translating HumanityOS](/library#translations).
- `icon`: the picture's name, a file in `data/gui/icons/` without its `.svg`. It can be a photograph or a
  painting too: a square `.webp` or `.png` of that name, 192 pixels wide or more, shows round and in its own colours, as
  Life's `sunflower-ship.webp` does. Put a file of your own in its place to change it.
- `page`: the desktop page it opens (`null` when the desktop has none). `section`: a part of that
  page, used only for the Dev page's parts and the world's character picker.
- `web`: the website's address for it, or `null`.
- Also allowed: `desktop_only` or `web_only` (`true`), `new` (`true` for a page that is planned
  and not built yet: it is not drawn), `developer` (`true` for a page that the desktop app lists only
  while Settings > Look and language > **Developer mode** is on, which it is from the start), and `_note`, a note for
  people that the app skips.

A category also has a `colour` and `items`.

## The four corners (`realms`)

Each of the four parts looks like this (shortened):

```json
{
  "id": "life", "label": "realm.life", "hint": "realm.life_hint", "icon": "home", "colour": "realm_life", "corner": "top_left",
  "page": "profile", "corner_hint": "realm.life_corner_hint",
  "groups": [
    { "id": "belongings", "label": "realm.group_belongings", "items": ["files", "market", "stuff"] },
    { "id": "you", "label": "realm.group_you", "items": [
      { "id": "profile", "label": "nav.profile", "hint": "realm.profile_hint", "parts": ["wallet"] }
    ] }
  ]
}
```

- `corner`: `top_left`, `top_right`, `bottom_left` or `bottom_right`, each used once. Swap two
  parts' corners to move them. The title screen follows: with the four corners chosen it lists the
  four parts in the same places (top left first), sharing `title_columns` (under `menu`) two a side.
- `page`: the page the corner opens, by its `id`: any item listed in this same part's groups. To
  have Life open your Files, write `"page": "files"`.
- `corner_hint`: the words that show when the pointer rests on the corner, a key in `en.json`. They
  say what the corner opens, so change them when you change `page`. (`hint` is the part's own
  words, shown where a press lists its pages: on a phone's Menu, for example.)
- `chat_corner`: `true` makes the corner the chat button: it says Chat and opens the chat box, and the part's pages stay
  in the column. Only the bottom right one has it.
- `first`: pages from `outside` that the part's list (More) opens with, above its groups. System's names the title screen
  and the website's front page; each shows where it exists.
- `colour`: one of `realm_life`, `realm_system`, `realm_play`, `realm_society`, theme colours you
  can change on the **Theme** page, **Menu and corners**, under **The four corners** (or in
  `data/gui/theme.ron`). Each comes with a brighter shade for the corner itself and a darker one for
  its name (`realm_life_bright` and `realm_life_deep`, for example); its icons stand on that one made a
  step darker. Pick what you like: the app keeps
  the three in order and turns an icon black or white where it could not be read.
- `items`: the `id`s of entries elsewhere in the file. To move a page to another group, or to
  another part, cut its id from one `items` list and paste it into another. **Every category and
  every item must be in exactly one group**: the file is refused if one is missing or listed twice.
  The icons in a corner's column stand in the order you write them, group after group, the first
  nearest the corner. The
  list page (System's **More**, and the Menu page) shows groups and pages A to Z instead.
- `parts`: the pages that share an item's button. Write the item as
  `{ "id", "label", "hint", "parts" }`: `id` is the page the button opens, `label` and `hint` are the
  button's words (keys in `en.json`), and `parts` lists the other pages by their `id`. Each of them
  shows a tab for every one in the top bar, after Back and Forward (in a narrow window and on a phone, a row
  under the bar). To give a page its own button again, take its
  `id` out of `parts` and put it in an `items` list. An `icon` beside them gives the button another
  picture.
- `label_style`, at the top of `realms`: `level` (the picture in the corner and the word beside
  it) or `diagonal` (the word at 45 degrees on a bigger triangle, whose size is **Corner triangle**
  on the **Theme** page, **Menu and corners**). Save, and the corners change at once.
- `icon_height`, at the top of `realms` (60 as it comes): how tall each page's icon with its name stands at most in its
  corner's column. A large screen shows them that tall, a smaller one 44 (the icons alone are always 44), where the window is
  tall enough for them all. On a lower window they stand closer
  together, down to 28, and where even that is too tall the last icon is **More**, which opens the list
  of all the part's pages. Any number from 28 to 96: try `72` for bigger targets, `32` to keep them
  close to their corners. With `label_style` set to `diagonal` there are no columns of icons, so a
  corner opens the list of its pages instead. Save, and the corners change at once.
- `names_width`, beside it (84 as it comes): the widest a corner's column may be with each page's name under its icon. A
  column is only as wide as its longest name asks, and a name longer than this stands on two rows or is drawn smaller, never cut. Any number
  from 48 to 200: try `110` if your names are long. Where the window is too low for the names, the icons stand alone.
- `names_from`, below it (1000 as it comes): the narrowest window whose columns have the names. A narrower one shows the icons alone, so
  its page keeps the room. Any number from 0 (always the names) to 8000.

## Step by step: put Websites first under Apps

1. Open your data folder (**Settings**, then **Data**, then **Open** beside "Game data (modding)")
   and open `gui/navigation.json` in Notepad.
2. Find the Apps category. Its items are:

   ```json
   "items": [
     { "id": "notes", ... },
     { "id": "calendar", ... },
     { "id": "calculator", ... },
     { "id": "music", ... },
     { "id": "websites", "label": "nav.websites", "hint": "nav.websites_hint", "icon": "website", "page": "websites", "web": "/websites" }
   ]
   ```

3. Cut the whole `websites` line and paste it as the first line of the list. Check the commas:
   every entry but the last ends with a comma, and the last has none. Moving the last entry is
   where a comma is most often lost.
4. Save the file.

## Seeing it in the app

The app reads the file again the moment you save it, with no restart. Open the Apps page (or rest
the pointer on Apps in the top row): Websites is now first in the second row, and first in the
Apps chapter of the Menu page.

The same way, while the app runs, you can:

- **Reorder** categories or items.
- **Move a page to another category**: cut its entry from one `items` list and paste it into
  another. The one-row bar's path follows, because a page's parent is the category it sits under.
- **Remove an item.** Its page then has no button in the top bar or the Menu page. (In the
  project's own copy a test refuses this: every page must have exactly one place in the file.)
- **Change a timing** in `timings`: `preview_rest_ms` from 50 to 2000, `preview_leave_ms` from
  0 to 5000. (To turn the preview off altogether there is a switch on the Theme page, Menu and corners.)
- **Change which words an entry uses**, to a word key the app already has.
- **Change an icon**, to the name of any file in `data/gui/icons/`. You can open one of those files in
  Notepad or a drawing program and change the drawing too, or add a file of your own: `README.md` in
  that folder says what a file may hold. A saved file shows at once.
- **Change which of the ten colours a category uses.** The colours themselves are theme colours:
  Theme, Menu and corners can change each one.

## What needs a restart, and what needs a developer

**A restart:** new words. The menu accepts only word keys that are in `i18n/en.json` when the app
starts. To give an entry new words, add the key to `en.json`, restart the app, then use the key in
`navigation.json`. (Changing the words of a key that already exists also needs a restart, for the
same reason: see [Translating HumanityOS](/library#translations).)

**A developer** (a change to the program, then a new build):

- A new page. `page` must name a page the app has; the file only places pages, it cannot make them.
- A new part of a page (`section`).
- An eleventh colour. A category's `colour` must be one of the ten: `nav_cat_humanity`,
  `nav_cat_play`, `nav_cat_chat`, `nav_cat_own_life`, `nav_cat_stuff`, `nav_cat_apps`,
  `nav_cat_library`, `nav_cat_dev`, `nav_cat_cheats`, `nav_cat_settings`.

**The website** does not read your data folder. Its menu is written into `web/shared/shell.js`
by a script, from the project's `data/gui/navigation.json`. Someone running their own copy of the
website edits that file in the source code and runs, from the source code's folder:

```
node scripts/gen-navigation.js
```

The project's checks fail while `shell.js` is out of date, so the two cannot drift apart.

## If something goes wrong

**You saved, and nothing changed.**
The app refused your file and kept the menu it had. It refuses the **whole** file for a single
mistake. The reason is in the app's log, `game.log` in the `logs` folder (on Windows
`%APPDATA%\HumanityOS\logs`, or beside the app in portable mode), on a line beginning
`data/gui/navigation.json was saved but cannot be read`, followed by what is wrong and in which
entry. The usual causes:

- A missing or extra comma, or a missing bracket.
- A field name the file does not know (a typing mistake in `label`, say).
- A word key that is not in `en.json`.
- A `page` the app does not have, or a page or website address in two entries.
- A `colour` not among the ten, or an `icon` with no file in `data/gui/icons/`.
- In `realms`: a category or item in no group, or in two; two parts in one corner; an `items` or `parts` id
  that is no entry of the file; an `icon` with no file; a group with nothing in it; a `page` that is not in one of that part's
  own groups; `icon_height` below 28 or above 96; `names_width` below 48 or above 200; `names_from` above 8000.
- A timing outside its range.

When the file is read, the log says `data/gui/navigation.json was saved: the top menu was read again`.

**You restarted, and the menu is the app's own again.**
Your file could not be read when the app started, so the app used its built-in copy. Settings,
Data lists the file under "Not used this run", with the reason. Fix it, save, and the running app
reads it at once.

**A page you moved is missing from the rows.**
An item with `"page": null`, `"new": true` or `"web_only": true` is not drawn on the desktop.

## More

The menu's design, including the parts still to come: [Navigation](https://github.com/Shaostoul/Humanity/blob/main/docs/design/navigation.md)
and [the navigation redesign](https://github.com/Shaostoul/Humanity/blob/main/docs/design/navigation-redesign.md).
