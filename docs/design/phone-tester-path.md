# The tester's path on a phone (2026-11-27)

The operator, 2026-11-27: "We still want to work on the phone since we need it to be usable to have
people test it for us." A tester with an Android phone uses the app (the APK, `android/README.md`); a
tester with an iPhone uses the website, since there is no iPhone app. Both are the test path, so both
are measured here, at the operator's phone: a OnePlus 9 Pro, about 412 x 915 points (CSS pixels on
the website), held upright and turned sideways, with the keyboard up wherever there is a text box.

This page is three things: the path a new tester walks, written from the code; what each page did on
a phone before this work and what it does now; and what is left, with why. The last part is the
checklist to hand a tester, and the list of things not to be surprised by.

## How it is measured

| | The app (Android) | The website (iPhone, any phone browser) |
|---|---|---|
| The check | `src/gui/phone_path_tests.rs` (in `just test-lib`, no GPU) | `scripts/phone-web.js` (`just verify-phone-web`, a headless Chromium on a throwaway profile) |
| What it draws | every first-run step, the passphrase window, the guided tour, Settings' sections each scrolled to, and every page the top menu offers as a tester who has joined a server sees it (the folded chat footer at the bottom) | every page in `scripts/lib/phone-path.json`, the chat's first-run guide at each of its six steps |
| Sizes | 412 x 915 upright, 915 x 412 sideways, Android's status and navigation bars taken off the screen the way the app does (`gui/visible_area.rs`), each page laid out as a phone lays it out (the sweep's thread is in the phone preview, `device::set_phone_preview_here`) | the same, emulating a touch phone ("pointer: coarse", "hover: none") |
| FIT | a word drawn past the side of the screen, or cut off by what holds it | the page scrolls sideways, or something reaches past the side outside a row made to scroll sideways |
| TAP | a control smaller than the theme's touch target (44 points) either way, the top menu's two rows included (FIT is measured under them: the second row slides sideways, the first puts the rest under More) | a control smaller than 44 x 44 CSS px (a link or a marked word inside a sentence excepted, as WCAG excepts it) |
| KEYBOARD | a text box tapped with the keyboard down, the keyboard then coming up (330 points upright, 190 sideways): the box ends above it, whole (not clipped by what holds it) | a text box tapped with the screen made as short as the keyboard leaves it: the box (its first line, for a tall one) is on screen and nothing fixed lies over it |
| COVER (2026-12-20) | (the app has no footer: its bottom strip is room every page already leaves) | the site's footer opened with its tab and the page scrolled to its end: the page's lowest words (in a box that scrolls inside the page, where that box shows them) end above the shell's bands at the bottom, the warning strip (or the corners' bar) and the open footer |
| Held at no fault | the first-run steps, the passphrase window, the tour, Settings > Account, Profile, Bugs | the welcome step, the first-run guide's six steps, Settings, Profile, Bugs, Download, How-to, Recovery, Market |
| The rest | held to `tests/fixtures/phone-path-budget.txt`, which only goes down (`PHONE_PATH_RATCHET_WRITE=1` locks a win in; `=init` installed it) | listed in the report |

**44 points.** Apple's minimum: "Provide ample touch targets for interactive elements. Try to
maintain a minimum tappable area of 44x44 pt for all controls" (Human Interface Guidelines,
Accessibility). WCAG 2.2's 2.5.5 Target Size (Enhanced) asks 44 by 44 CSS pixels; its AA level,
2.5.8, asks 24 (`docs/design/wcag-audit-2026-10-23.md` holds the website to that already). Android's
Material guidance is 48 dp. The app's touch target is the theme's `touch_target` (Settings >
Widgets), 44 by default; the website reads the same number as `--touch-target`
(`scripts/gen-theme-css.js`).

## The path, from the code

### The app on an Android phone

1. **First open.** Android always keeps the app's files in its private folder, so the "where should
   HumanityOS keep your files?" step never shows (`src/android.rs`). The first-run card opens
   (`src/gui/pages/title.rs`).
2. **Welcome.** Get Started, or Skip setup (offline). On a phone Skip lands on the Chat page, as
   Finish Setup does: there is no 3D world on a phone yet.
3. **Connect to a Server.** The address box (empty means the official server), Connect, then
   Continue; Skip stays offline; Back.
4. **Your Identity.** Display Name. Generate New Identity makes the key, opens the passphrase window
   (two boxes, each with the Show/Hide eye, `widgets/secret_field.rs`; Encrypt Key, or Skip, which
   keeps the key only until the app closes), then shows the 24 recovery words covered: hold to show
   them, then I wrote them down. Or Restore an existing account: the 24-word box, its words numbered
   under it as they are typed, Recover.
5. **You're Ready.** Enter HumanityOS opens the Chat page (on a phone).
6. **The guided tour** (`src/gui/first_minutes.rs`) starts over the first page.
7. **The top menu.** Since 2026-11-30 a phone shows ONE row by default (`src/gui/pages/menu/bar.rs`,
   docs/design/navigation-redesign.md): Back, Forward, the Menu button, where you are (H, the
   parent page, the page) and the bell; the Menu button opens the Menu page, every page in one list,
   with Help and How buttons show (the phone's own Back button closes it). The two rows below are a
   choice there (Top bar, in the Menu's last chapter). The two rows (`src/gui/pages/escape_menu.rs`, from `data/gui/navigation.json`): the primary
   row (the categories that fit, the rest under More, `docs/design/navigation.md` section 7), the
   bell, and the second row of the chosen category, which slides sideways under the finger for the
   tabs that do not fit (no More of its own on a phone). On a phone both rows are a finger tall and
   every button in them at least the touch target (2026-11-28, BUG-417: they were 36 and 30 points).
   Every page it offers is in the sweep.
8. **Settings** and its sections: on a phone held upright the sections are one box across the top
   (Settings, then a box naming the section shown: Account), and each section gets the whole width.
9. **Profile** (Your life > Profile), **Help** (the help panel, `widgets/help_modal.rs`) and the
   **glossary**: a marked word (underlined in the accent colour) opens its card when TAPPED on a
   phone, and the next tap closes it.
10. **Reporting a bug**: Dev > Bugs. Title and description (both kept above the keyboard),
    severity and category, Submit Report. The report goes to the connected server
    (`POST /api/bugs`, `src/relay/api.rs` `create_bug`, kept in the server's `bug_reports` table),
    whose Bugs page lists it for everyone; who sent it, and from what, only its admins and
    moderators see (BUG-280). The answer names its number ("Bug #12 saved").

### The website on an iPhone (or any phone browser)

1. **/chat** with no key opens the open channels to read (`/chat/read`, `web/chat/index-preflight.js`).
2. **Choose a name to join in** opens the front door's welcome step
   (`/start?welcome=1&return=/chat`, `web/pages/start-app.js`): the name box, Join.
3. **Back on /chat** the page makes the key and the chat is there, with one line over the message
   box until the 24 words are saved (`web/chat/chat-save-words.js`, since 2027-01-01). The guide
   (`web/chat/chat-onboarding.js`) opens from Help: choose a language, then see your identity, the covered
   24-word recovery phrase and the passphrase box for an encrypted backup, what Humanity is,
   how to meet people, and the final ready screen.
4. **The top menu at phone width** is the More pages button (the drawer of every page); turned
   sideways (wider than 768 px) the row of tabs shows.
5. **Settings, Profile, Bugs, Download, How-to, Recovery** (the "I lost my phrase" page).
6. **Reporting a bug**: /bugs, the same server route as the app.

## Each page, before and after

### The website (`just verify-phone-web`, 2026-11-27)

Before: 796 faults in 24 page views (12 pages, upright and sideways). Almost all were the shell every
page shares, so they were fixed once, in `web/shared/theme.css`:

| Fault | Where | Fix |
|---|---|---|
| TAP: 16 to 33 px controls | the bottom strip's What this means (94 x 16) and Mute (29 x 16), the footer's tab (71 x 24) and links (24 tall), the header's Aa (32 x 28) and More pages (38 x 28), the row of tabs turned sideways (33 tall), the help (?) buttons (22 x 22), Settings' sliders (16 tall), Download's buttons (33 tall), the welcome step's two links | "pointer: coarse": every control at least `--touch-target` (44) both ways; links in a sentence keep their size |
| KEYBOARD: the box under something fixed | Bugs, Profile, Recovery, the welcome step: with the keyboard up the bottom strip, the footer's tab or the fixed top menu lay over the box being typed in | the strip and the tab step aside while a text box is typed in; scroll padding keeps a focused box clear of the menu |
| The first-run guide | Skip intro (70 x 26), Next (83 x 35), Link this device (235 x 39); on step 2 the 24 words in four fixed columns, the fourth past the screen's edge, so the whole guide scrolled sideways; the passphrase box's Show eye 36 x 36 | the same rules (the guide's buttons are plain buttons); the words take as many columns as fit (`web/shared/phrase-cover.js`, as the app's did in BUG-409); the eye is `--touch-target` on a touch screen (`.hos-secret-toggle`) |
| Settings | the footer's tab, a finger's size now, stood over Reset to Defaults on the fixed action bar | the bar stands above the tab on a touch screen (`web/pages/settings.html`); since 2026-12-22 a phone's tab stands in the warning strip's last row, at its right end, over no page at all (`web/shared/shell.js`, held by `scripts/tests/site-footer-web.test.js` 5) |

After: no fault on any held page (the welcome step, the guide's five steps, Settings, Profile,
Bugs, Download, How-to, Recovery), upright or sideways. Left: the chat's read view (`/chat/read`,
phonechat's lane this wave) keeps one Refresh at 91 x 43.

Screenshots of every page each way: `just verify-phone-web --shots <dir>`.

### The website's footer (COVER, 2026-12-20)

Seen on the Menu and Settings pages at 412 wide: the site's footer (the licence, GitHub, the mirror,
Privacy, the content policy; 151 px tall there) lay over the bottom of the page. It was built open
and folded a moment later on a timer, so it stood there while the page loaded; and opened with its
tab, the page kept room for the warning strip only, so its last lines and every window-tall page
box ran on under it. Before, with the new COVER check: Menu upright, its last line ending at y 773
under the open footer from y 662, and sideways at y 324 under 273; Settings upright at y 715.

| Fault | Where | Fix |
|---|---|---|
| The footer over the page while it loads | every page | built folded, or open as it was left (`web/shared/shell.js`, `footerFold`; `scripts/tests/site-footer-web.test.js`) |
| COVER: the page's end under the open footer | every page, Menu and Settings measured | the room every page keeps is `--hos-bottom-h`, the strip's and the open footer's: the spacer that ends every page, each window-tall page box and each element standing at the bottom (`scripts/tests/wip-strip-room-web.test.js`) |
| TAP: Settings' switches 16 x 16 | Settings, upright and sideways (from its rung 4 look, 2026-12-20: the shared check box stood in a finger's square by its margin, which takes no tap) | on a touch screen `.hos-check` is the finger's square itself, its 16 px face drawn in the middle (`web/shared/theme.css`) |
| TAP: Settings' AI row 163 x 28 | Settings sideways (its section list's rows, the app's 28 px) | the list's rows a finger tall on a touch screen (`web/pages/settings.html`) |
| TAP: the corners' Back 54 x 36 | Menu sideways (turned sideways a phone shows the four corners, whose Back and Forward kept the desktop bar's 36 px) | a finger's size on a touch screen (`web/shared/shell.js`) |

After: see the run in this change's commit. Checked against the code 2026-12-20:
`scripts/phone-web.js` (`COVER`).

### Any page by name, and every page with the app's look held (2026-12-22)

`--pages laws` passed having opened nothing: a name the list lacked was dropped without a word, so
several pages were called checked that never were. A page asked for by name is now opened and held,
on the list or not, and a name that is no page of the website is an error. The list gained every page
rung 4 of web-native-parity.md has moved onto the shared widgets (48 pages, 96 views), four are
measured at once, and each is measured once it has loaded rather than three seconds after it was asked
for. What the pages it had never opened showed:

| Fault | Where | Fix |
|---|---|---|
| TAP: links 7 to 42 px wide, 19 tall | Devlog, the Follow line | a finger's size on a touch screen (`web/pages/devlog.html`) |
| TAP: the function keys 32 tall | Calculator sideways | the touch size went by width, not by touch (`web/pages/calculator.html`) |
| TAP: links 16 to 23 tall | Library, a link that is a table cell's or a short line's only link | `web/pages/library.html` |
| TAP: 105 x 19 and 40 tall | Apps, In the desktop app; the Widget Playground's state buttons | `web/pages/apps.html`, `web/pages/widgets.html` |
| TAP: the notes' order 203 x 31 | Notes upright, signed in | an old 24 px rule by its id won over the shared drop-down's; removed (`web/shared/theme.css`) |
| KEYBOARD: the stream's name under the server strip | Watch sideways | on a screen under 300 px tall the strip scrolls away with the page (`web/shared/server-strip.js`) |
| COVER: the page's end, wrongly | Laws, Ops, Home plans | the check read the words inside a shut fold, which nobody can see (`scripts/phone-web.js`) |

Checked against the code 2026-12-22: `scripts/phone-web.js` (`pagesOf`, `settled`).

### The app (`src/gui/phone_path_tests.rs`, 2026-11-27)

Before, on the tester's own path (the sweep's first run; a fault is counted once per way the phone
is held):

| Page | Before | Fix |
|---|---|---|
| Every page | the bottom strip's What this means (93 x 16) and Mute (29 x 16), clickable words egui never raises; held upright, the strip's controls stood beside its words and left them a column about 65 points wide, so the warning took 166 to 245 of the phone's 915 points (`tests/snapshots/phone_settings.png`) | `widgets::touch::link`: the same words as a frameless button at least the touch target; under 600 points wide the words take the whole width and the controls a row under them, as the website's strip wraps (`bottom_strip.rs`, held by `on_a_phone_held_upright_the_warning_stays_a_few_lines_tall`) |
| Welcome, Server, Identity, Ready | Skip setup, Skip, Back and Restore an existing account as egui small buttons (about 16 tall); the server step's note ran past the right edge (11 to 460 on a 412 screen); Skip setup entered the 3D world, which a phone never builds | `widgets::touch::small_button` (all 73 in the app, `tests/touch_widgets_lint.rs`); the note wraps; Skip setup opens the Chat page on a phone |
| Identity, Restore | the name box 30 tall, the recovery phrase box 38 | `TouchField::touch` (a box at least the touch target tall) |
| The passphrase window | both boxes 21 tall; Skip (not kept after the app closes) ran past the window's edge; the eye 8 points past the room (the box's own margin not taken off) | the touch boxes; every button row in the window wraps; the eye fits |
| The guided tour | nothing of its own | |
| Settings > Account (and every section) | the section column left the sections about 200 points: "Connect to a server to export or erase." and two more ran past the right edge | on a narrow screen the sections are one box across the top (Section: Account) and each gets the whole width |
| Profile | boxes squeezed to 32 x 21 beside their labels; two boxes not brought above the keyboard | `form_row` puts the label over the box when there is no room beside it; `visible_area::add_kept` |
| Bugs | the title box 21 tall; with the keyboard up (sideways) neither box came above it: of the 198 points left, the top menu took 89 and the page's header, held above its scroll area, about 70, leaving the form 26; the chat footer's Open in Chat and Show more 16 tall | `add_kept`/`keep_in_view` on both boxes; the page's header scrolls with the form (as the website's does); the warning and the folded chat footer step aside while a box is typed in on a phone (as the website's strip and footer tab do); `touch::link` |
| Glossary words, every page | the card opened only while a pointer rested on the word | a tap opens it, the next tap closes it |

## What is left, and why

1. **A screenshot ON a bug report.** A report carries words only, in both apps, and the server's
   `bug_reports` table has no place for a picture. Until it does, both Bugs pages say how to show
   one: take the screenshot, then post it in the chat with the report's number (the chat's attach
   button sends pictures from a phone: Android's own picker in the app, `chat/attach_android.rs`, and
   the file picker on the website). The real fix touches the server's storage (a column added with
   ALTER, `docs/ai/storage.md`'s rule), its upload route (the per-session upload token) and both
   Bugs pages, so it is its own piece of work: recommended next, since it is the one step of the
   tester's path that still needs a workaround.
2. **The pages under the native budget** (`tests/fixtures/phone-path-budget.txt`): every page the
   menu offers was measured, and the ones not on the tester's own path keep the faults listed
   there, mostly text boxes not yet a finger's height and rows of small controls. Each is fixed the
   same way as the path's (`visible_area::add_kept`, the touch widgets) and its number lowered.
   Each scene is measured once egui's scrolling has settled, so a Settings scene is its own
   section. A few budgeted sections show this computer's own state (Settings > AI lists the models
   installed here, Audio the sound devices, Media whether ffmpeg is found), so installing or removing
   one can move that section's count: re-measure it then, never loosen a held scene.
   Settings > Data draws its list of data files "not used this run" from a fixed sample while the
   sweep measures it (2026-11-29, data_folder.rs `not_used_here`): the real list is shared by the
   whole test process, and the data loaders' own tests fill it with their temp folders' broken files
   (19 faults inside `just verify` where the sweep alone counted 8), so until then the section was
   held to no number and its phone layout went unmeasured.
   Pages made of columns side by side (Crafting, Studio, the Solar System map) show ONE column at a
   time where their columns do not fit, with a row of buttons along the top naming each
   (`widgets/one_pane.rs`, 2026-12-07: egui 0.35 stopped a side panel running past the room left
   for it, so on a phone a column was cut off and the middle one left a sliver). Each scene measures
   the column the page opens on (the recipe list, the preview, the map), so the others (Crafting's
   categories and details, Studio's scenes and stream settings, the map's bodies and details) are
   not measured yet.
3. **Help on a phone.** The help panel lists a desktop's keys and is not drawn on a phone (no F1,
   2026-11-23); the planned Menu holds help for phones (`docs/design/navigation-redesign.md`).
4. **Hint mode Hover** shows a control's words only while the pointer rests on it, which a finger
   cannot do; the default, Full, shows them under each control, and a phone should stay on it.
5. **Settings' section cards run past the right edge on a phone.** Several sections further down
   (the budgeted ones) lay out about 1,400 points wide, which widens the whole scroll's content, so
   every section's frame, Account's too, loses its right border off the screen (the words inside
   wrap and fit; measured 2026-11-27). Fixing those sections' rows (the budget's Settings lines)
   brings the frames back inside.
6. **The chat page** (its rooms, its composer, its read view's Refresh at 91 x 43 on the website) is
   the phone chat work of the same wave, not this page's.
7. **Only the phone proves the rest**: real keyboards differ in height, Android's gesture bar is
   thinner than the three buttons measured here, and the website's "pointer: coarse" rules need a
   touch screen to show (a desktop browser never sees them).

## For a tester

Before you start, on a phone:

- Android: install the APK (`android/README.md`, "Install it on your phone"). iPhone: open
  united-humanity.us/chat in Safari.
- Make your key, write the 24 words on paper, choose a passphrase (the eye beside the box shows
  what you typed), choose a name, join the server.
- Walk the pages the top menu offers; turn the phone sideways now and then; type in every box you
  meet.
- Found something wrong? Dev > Bugs in the app, or united-humanity.us/bugs: a title, what happened,
  Submit. Then post a screenshot in the chat with the report's number.
