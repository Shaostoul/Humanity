# Changing the top menu

**Checked against the code 2026-12-11:** `src/gui/navigation.rs` (the reader and its rules),
`src/engine/hot_reload_gates.rs` (the live reload), `scripts/gen-navigation.js` (the website's
copy), and `data/gui/navigation.json` as shipped.

The buttons along the top of the HumanityOS desktop app, and the Menu page that lists every page,
are drawn from one text file. You can reorder them, move a page to another section, or change a
timing, and see the change the moment you save. This guide shows how, and says which changes
need more than the file.

If you have never changed one of the app's files before, read
[Modding basics](/library#modding-basics) first: it explains where your data folder is and how to edit
a file safely.

## What is the top menu?

The app sorts its pages into ten sections, called categories in the file: Life, Stuff, Chat,
Humanity, Apps, Library, Play, Dev, Cheats and Settings. Each category is a page of its own, and
most hold other pages (their items): Apps holds Notes, Calendar, Calculator, Music and Browser, for
example. Cheats holds none: its page is the whole category.

On a computer the top bar shows them as **two rows**: the categories along the top, and under them
the pages of the category you are in. You can switch to the one-row bar a phone uses (Back,
Forward, the **Menu** button and the path of where you are) in **Settings**, **Appearance**, under
**Top bar**; the Menu page has the same choice under **How buttons show**. Both bars, and the Menu
page's list of every page, come from the same file.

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
| `menu` | The Menu page's chapters after the categories (Help, How buttons show) and how many columns its title area uses. |
| `today_row` | What the **website's** single row shows. The desktop app does not draw it. |

One entry looks like this:

```json
{ "id": "calculator", "label": "nav.calculator", "hint": "nav.calculator_hint", "icon": "grid", "page": "calculator", "web": "/calculator" }
```

- `id`: the entry's name in this file, unique.
- `label` and `hint`: not words, but **keys** that name words in `i18n/en.json` (the button's
  name, and what it says when you rest the pointer on it). See [Translating HumanityOS](/library#translations).
- `icon`: the picture's name.
- `page`: the desktop page it opens (`null` when the desktop has none). `section`: a part of that
  page, used only for the Dev page's parts and the world's character picker.
- `web`: the website's address for it, or `null`.
- Also allowed: `desktop_only` or `web_only` (`true`), `new` (`true` for a page that is planned
  and not built yet: it is not drawn), and `_note`, a note for people that the app skips.

A category also has a `colour` and `items`.

## Step by step: put Browser first under Apps

1. Open your data folder (**Settings**, then **Data**, then **Open** beside "Game data (modding)")
   and open `gui/navigation.json` in Notepad.
2. Find the Apps category. Its items are:

   ```json
   "items": [
     { "id": "notes", ... },
     { "id": "calendar", ... },
     { "id": "calculator", ... },
     { "id": "music", ... },
     { "id": "browser", "label": "nav.browser", "hint": "nav.browser_hint", "icon": "website", "page": "browser", "web": "/websites" }
   ]
   ```

3. Cut the whole `browser` line and paste it as the first line of the list. Check the commas:
   every entry but the last ends with a comma, and the last has none. Moving the last entry is
   where a comma is most often lost.
4. Save the file.

## Seeing it in the app

The app reads the file again the moment you save it, with no restart. Open the Apps page (or rest
the pointer on Apps in the top row): Browser is now first in the second row, and first in the
Apps chapter of the Menu page.

The same way, while the app runs, you can:

- **Reorder** categories or items.
- **Move a page to another category**: cut its entry from one `items` list and paste it into
  another. The one-row bar's path follows, because a page's parent is the category it sits under.
- **Remove an item.** Its page then has no button in the top bar or the Menu page. (In the
  project's own copy a test refuses this: every page must have exactly one place in the file.)
- **Change a timing** in `timings`: `preview_rest_ms` from 50 to 2000, `preview_leave_ms` from
  0 to 5000. (To turn the preview off altogether there is a switch in Settings, Appearance.)
- **Change an icon, or which words an entry uses**, to an icon name or a word key the app
  already has.
- **Change which of the ten colours a category uses.** The colours themselves are theme colours:
  Settings, Appearance can change each one.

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
- A new picture for a category. A category's `icon` must be one the desktop app can draw.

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
mistake. The reason is in the app's log, `run.log` in the `logs` folder (on Windows
`%APPDATA%\HumanityOS\logs`, or beside the app in portable mode), on a line beginning
`data/gui/navigation.json was saved but cannot be read`, followed by what is wrong and in which
entry. The usual causes:

- A missing or extra comma, or a missing bracket.
- A field name the file does not know (a typing mistake in `label`, say).
- A word key that is not in `en.json`.
- A `page` the app does not have, or a page or website address in two entries.
- A `colour` not among the ten, or a category `icon` the desktop cannot draw.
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
