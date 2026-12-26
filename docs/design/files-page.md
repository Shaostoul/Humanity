# The Files page: one page for the files on this computer, on a server, and in between

**Status (2026-12-11):** built on both apps. The page started as the Media page (2026-10-11,
v0.1485.0), took its three panes and in-place editing in v0.1521.0, became the Files page and took
in the developer's Files page and the website's Shared Files page in v0.1524.0 (2026-10-19), and got
its red, green and blue places on 2026-11-03. Your folders (desktop only) shipped in v0.1516.0.
Planned and not built: the Tiles and Content views (section 7), the person's own private files kept
sealed on a server (listed under the red group's design, nothing built).
**Code:** `src/gui/pages/files.rs` and `src/gui/pages/files/` (52 files, 21 of them tests),
`src/gui/widgets/file_browser.rs` with `file_views.rs`, `file_badge.rs`, `file_caution.rs`,
`file_picker_memory.rs`; the website's `web/pages/files.html` and `web/pages/files-*.js`; the
relay's `src/relay/files*.rs`, `src/relay/resumable.rs` and `src/relay/storage/files*.rs`.
**Data:** `data/files/kinds.json`; per person `config.json` fields, `media_from_here.json` and
`file_picker.json` (section 3). **Related:** [files-showcase.md](files-showcase.md) (the 265 KB
design and build log this page came from), [media-round-5-plan.md](media-round-5-plan.md),
[model-viewer.md](model-viewer.md), [model-inspector.md](model-inspector.md),
[media-player.md](media-player.md), [file-transfer-at-scale.md](file-transfer-at-scale.md),
[ui-system.md](ui-system.md).

This document describes the page as it stands. The decisions, the operator's answers and every
review round that led here are in [files-showcase.md](files-showcase.md); read it for the WHY of a
rule, not for the current file names (its early sections use "Media" and paths that have since
moved, as its own header warns).

## 1. What it is for

The operator asked on 2026-10-10 for "a media page" that "can showcase all the images,
screenshots, videos, 3D models we upload with HumanityOS", with categories and "a section that's
like sharing/pinning other people's photos/videos". On 2026-10-19 he asked "What's the real
difference between these two? Why would we not want to merge them?" about the Media page and the
developer's Files page, so one page now does three jobs:

- **Look through files on this computer**: the app's own folder (to read and edit its data files,
  which is how a modder changes the game without rebuilding it) and folders the person chose.
- **Share files on a server**: pictures, videos, 3D models, copies of homes ([home-showcase.md](home-showcase.md)),
  sounds and other files people put on a server's Files page, with categories, picks, a featured shelf, licences and labels.
- **Run the server's file library**: the public Shared files, and an Admin place for the server's
  admins (categories, suggestions, storage meter, copyright reports).

## 2. How it works

### 2.1 The page and its places

`files::draw` (src/gui/pages/files.rs:939) is the page's entry, reached through
`GuiPage::Files` in `src/gui/dispatch.rs`; the navigation entry is `files` in
`data/gui/navigation.json` (in the `stuff` category). Its state is `FilesState`
(files.rs:276), kept as `GuiState.tools.files` (`FilesState`, declared in `src/gui/areas/tools.rs`, checked 2026-12-16).

The left pane starts with the PLACES (`Place`, files.rs:252; drawn by `files/places.rs`), grouped in
the launcher's colours because the operator asked for "R for private, B for servers" (2026-11-03).
The colours are the theme tokens `danger`, `success` and `info`, so the Settings theme moves them.

| Group | Place | What it shows | Code |
|---|---|---|---|
| Red, private, on this computer | HumanityOS folder | The app's own folder (`data/`, `assets/`, `mods/`) as a tree, a text file's contents to read and edit, with Save | `files/app_folder.rs` |
| | Your folders | Folders on this computer the person added, to browse and pick files from (desktop only) | `files/your_folders.rs` |
| Green, what you share | Yours on <server> | Only this person's items on the server's Files page, in the same panes | `files.rs` `list_filters` |
| | Your shared files | This person's files in the server's Shared files | `files/shared_files.rs` |
| Blue, what everyone shares | Shared on <server> | The server's Files page: the place the page opens on | `files/panes.rs`, `list.rs`, `viewer.rs`, `item_view.rs` |
| | Shared files | The server's public file library (`GET /api/uploads`), with Upload and Remove | `files/shared_files.rs` |
| | Admin (admins only) | Settings, categories, suggestions, the storage meter, copyright reports | `files/admin.rs`, `takedown.rs` |

`Place::on_this_computer` marks the two red places: no server's state belongs to them.

### 2.2 Three panes, or the Gallery

Shared on <server> (and Yours on <server>) is three panes (`files/panes.rs`, using
`widgets/panes.rs`): on the left the list (`files/list.rs`), in the middle the chosen item shown to
fit (`files/viewer.rs`: a picture, a video, a sound's waveform, a 3D model, or a file's card), on the
right everything about it (`files/item_view.rs`). Side by side on a wide window, stacked on a tall
one. The view switch in the heading row (`panes::draw_switch`) offers Panes or Gallery; the Gallery
is every item as a tile with its actions (`files/tiles.rs`). The choice is saved as
`files_layout` in config.json.

The left pane holds, top to bottom: the places; the uploads in progress with their bars
(`files/uploading.rs`); the person's own uploads waiting to be published and the server's unfinished
uploads this app lost track of (`files/waiting.rs`); the featured shelf; the filters (category,
kind, person, Sort, My picks, a title search: `files/filters.rs`); every item as a row; and the
foot, with "Report a copyright problem" and the public takedown log. The next page of the list is
asked for once when the list's end comes into view (`more_when_seen`), with a More button for
keyboards.

### 2.3 An item

The details pane (`item_view.rs`) shows the title, uploader and category, labels, "Kept by the
server", "Members only", the counts (picks, views, downloads), the buttons (Copy link to
`https://<host>/files/<id>`, Edit, Pick, Keep, Report, Remove item, Report a copyright problem,
and for admins the three Feature choices), the description, the licence linked to its deed, and
every file of the item with Download (and View in 3D on a `.glb` or `.stl`, through
`src/gui/model_view/`).

**Edit is in place** (operator, 2026-10-19: "just change the details panel on the right to accept
edits"): Edit turns the details pane into the form (`files/edit.rs`), whose parts are the words,
the licence, who can see it, and the item's files and cover (up to 19 added files and a cover since
round 5). Leaving with unsaved changes asks first (`item_view::draw_page_dialogs`).

**Opening** (`files/open.rs`): Play here fetches a video or sound to a temporary part file on a
worker thread and plays it in the app's own player (`crate::media::VideoPlayer`, the one in-world
screens use) or through `widgets/sound_view.rs`; its sound goes through the app's mixer, which the
engine syncs each frame (`files::sync_sound`, called from `src/engine/frame_audio.rs`). Download
saves one file into the downloads folder through the relay's counting route
(`/api/files/download/<id>`), streamed to a hidden part file and named only once the last byte is
in (`src/net/part_file.rs`).

A Files item posted in chat is a card (`files/chat_card.rs`, 2026-10-17) that opens the same item
in a window over the chat (`files::draw_item_window`).

### 2.4 Adding a file

There are three ways in, and all open the same short form (`files/add.rs`): **Add to Files** (the
in-app file picker, several files at once), **dropping files** on the window (anywhere on the page;
`offer_drop_anywhere` is also called from `src/engine/frame_ui_run.rs`, so a drop on another page
offers it too), and **Your folders** (tick files, then Add to Files). The first file is the item,
the rest its added files. Put on the Files page does the same for a file already in Shared files.
Nothing leaves the computer until the person presses Upload.

Before a file leaves, it is cleaned on this device (location and other hidden details removed:
`src/net/file_clean.rs`, `files/shared_upload_step.rs` for Shared files). A file the clean could not
check is asked about ("Send it anyway, or don't send?", BUG-264 and BUG-275, fixed 2026-11-07).

### 2.5 Resumable uploads

The operator asked "What if I want to upload a multi-GB file?". `files/resumable.rs` sends a file in
pieces on a worker thread (`work`):

1. The file's BLAKE3 hash, read a megabyte at a time (the server checks the finished file against
   it).
2. `POST /api/upload/resumable` with the name, size, type and hash; the answer gives the upload's
   id and the largest piece the server takes. The id, path, size and modification time go into
   `files_unfinished_uploads` in config.json, so an upload a restart cut off is offered again.
3. `PATCH /api/upload/resumable/{id}?offset=<n>` for each piece (at most 64 MiB,
   `upload_waits::piece_size`). A dropped connection or a server error waits longer each time,
   asks the server how far it got, and carries on; ten of the same server error in a row stop with
   the server's words and Retry. A 429 with the role's allowance shows when it resets and resumes by
   itself. A 507 (no room) keeps the upload on the server for a day.
4. The finished upload is published then (`files/publishing.rs`), because a signature is good for
   five minutes and an upload can take hours.

Pause, Resume, Retry and Cancel reach the worker through `resumable::Control`. A Cancel is asked of
the server again while it is busy and is only called "Cancelled" when the server confirms
(`files/upload_cancel.rs`). The upload token rides in the `X-Upload-Token` header, never an address,
and is hidden from every word shown. `files::poll_upload` runs every frame whatever page is open
(`src/engine/frame_ui_run.rs:103`), so an upload carries on while the person is elsewhere.

### 2.6 Nothing on the frame but drawing

Every request is a `Job` (files.rs:156) sent with `spawn` to a worker thread; its answer is read on
a later frame by `poll` and handled by `on_done`. A list answer carries the filters' generation it
was asked under, so an answer for filters that have since changed is dropped.

The page's state belongs to one server and one person: when either changes, `sync_server` forgets
all of it except the records of unfinished uploads, which say which server and person each is for.

### 2.7 Who sees what

The relay decides. A signed list request from a member of the server gets members-only items too;
anyone else gets the public ones; on a members-only server, nothing. Someone not signed in is told
"Sign in to this server to see its members' media." (`SIGN_IN_LINE`). A members-only item's file is
fetched with a ten-minute ticket for that one file (`files/ticket.rs`), asked for with the upload
token in a header, so the transfer's address carries no token. Pictures follow the chat's rules
(`gui/pages/chat/attach_view.rs`): a labelled item (Spoiler, Flashing lights, Graphic) shows its
label until clicked, and the protected setup hides labelled items altogether.

### 2.8 The file browser widget

`src/gui/widgets/file_browser.rs` (v0.708) is the app's one file picker, deliberately in-app and
not the operating system's dialog, so it looks and behaves the same everywhere. The caller keeps a
`FilePickerState` (made with `FilePickerState::new(exts, max_size)` and builder methods
`with_pick_verb`, `with_extra_root`, `with_folder_marker`, `multiple`, `starting_in`, or
`new_dir_picker` for choosing a folder) and calls `file_picker_modal` each frame, which returns
`FilePickerResult::Open`, `Cancelled` or `Picked(paths)`. Files over `max_size` are listed greyed
with their size. Files dropped on the window while it is open are its choice.

Its views are List, Details (a sortable table) and Pictures (1 to 8 across, with previews from
`widgets/thumbnails.rs`), in `widgets/file_views.rs`; every entry carries its type's badge
(`widgets/file_badge.rs`: a drawing, a word and a colour). `widgets/file_picker_memory.rs` remembers
favourite folders and the last folder picked from, for every picker. About 25 files call it: the
chat's attach, the Files page, Music's import, the video screens' "play a file", Settings' storage
move and map packs, Server Settings' held files, the update offer and more
(`grep -rln file_browser src`).

### 2.9 The website's mirror

`web/pages/files.html` loads `files-app.js` (the list, filters and actions), `files-places.js`,
`files-panes.js`, `files-item.js` (the item's own page at `/files/<id>`), `files-edit.js`,
`files-add.js` and `files-upload.js` (the resumable upload), `files-shared.js` (Shared files),
`files-admin.js`, `files-takedown.js`, `files-sound.js`, `files-space.js` and `files-names.js` (what
an item, its kind and its file are called). Two differences are on purpose:

- **No Your folders**: the operator, 2026-10-13, no website version, because a web page cannot look
  through a folder the same way in every browser.
- **The red place is the server's data folder**, not the app's own folder (`files-folder.js`,
  "The server's data folder"), shown only to that server's admins (BUG-206, 2026-10-20), because a
  website reaches only the server's `data/` through `/api/data-files`.

The relay serves `/files/<id>` itself (`src/relay/files_page.rs`): the website's page with the
item's Open Graph tags written in, so a link shared on a social site shows a preview.

### 2.10 The server side, in short

Another document covers the relay; in short: `src/relay/files.rs` holds the routes (registered in
`src/relay/mod.rs` `build_router`, lines 1440 to 1496, and gated with uploads by
`Feature::Uploads`), `src/relay/storage/files.rs` the six tables (`media_items`,
`media_categories`, `media_category_suggestions`, `media_picks`, `media_item_files`,
`media_licence_log`; the SQLite tables and JSON fields keep their `media` names on purpose). Public
files live in the uploads folder; members-only files in `data/media-members/`, served only through
`GET /api/files/file/{id}`; uploads not yet published wait in `data/media-waiting/`, which nothing
serves. Every write is a signed request (Dilithium3, the "Signed requests" row of
[cryptography.md](../reference/cryptography.md)) whose purpose names its target, such as
`media_pick:<item id>`, so one signature is good for one thing. Copyright reports are
`src/relay/files_takedown.rs`; edits `files_edit.rs`; counts `files_counts.rs`; tickets
`files_ticket.rs`; pieces `resumable.rs`.

## 3. Data and modding

| File | Format | What it holds | Reload |
|---|---|---|---|
| `data/files/kinds.json` | JSON | The kinds of item: `id` (the word the relay stores: `picture`, `video`, `model`, `home`, `file`), `label` (the filter's name), `one` (one item's name), `mark` (the picture a tile without a thumbnail shows: `picture`, `play`, `box`, `home`, `page`) | Read by `files/kinds.rs`; a new kind must be added in the relay (`storage/files.rs` `KINDS`) and here together, or the relay's filter refuses it |
| `config.json` `files_folders` | list of paths | Your folders | Saved with the other settings |
| `config.json` `files_layout` | `panes::Layout` | Panes or Gallery, and the panes' split | Saved with the other settings |
| `config.json` `files_unfinished_uploads` | list of `resumable::Unfinished` | Uploads a restart cut off | Saved with the other settings |
| `media_from_here.json` (beside config.json) | JSON | A private record of what this computer put on which server's Files page, so Your folders can mark those files; never sent anywhere | `files/from_here.rs` |
| `file_picker.json` (beside config.json) | JSON | The pickers' favourite folders, last folder, view and how many across | `widgets/file_picker_memory.rs` |

A server's categories, labels, licences and settings are the server's own data, edited by its
admins in the Admin place, not files a modder edits.

**Editing the app's own files** is a feature of the HumanityOS folder place: Save keeps the
previous version beside the file as `<name>.bak` (one copy), and "Put back the previous version"
restores it. The app's loaders read files by their own endings, so a `.bak` is never read as data.
A file that is not text, or is over 2 MiB (`app_folder::MAX_TEXT`), is described, not opened. A
file in `data/library/` that the Library catalogs opens in the Library with "Open in the Library".

## 4. Interfaces

- **Called by the engine every frame**: `files::poll_upload` and `files::offer_drop_anywhere`
  (src/engine/frame_ui_run.rs), `files::sync_sound` (src/engine/frame_audio.rs).
- **Called by other pages**: the chat draws Files cards (`files::chat_card`) and the item window;
  Settings > Privacy "Files in messages" and Settings > Data "Kept files" are drawn by
  `files/in_messages.rs`; Server Settings keeps one line pointing to the Admin place.
- **Calls**: the relay's routes (`/api/files/*`, `/api/upload/resumable*`, `/api/uploads*`,
  `/api/files/takedown*`), `crate::media` for playback, `gui::model_view` for 3D, the chat's report
  dialog (`chat::draw_report_dialog`), `engine::protected` for the protected setup's rules.
- **Signed purposes** the page sends (each with its target): `media_publish`, `media_remove`,
  `media_pick`, `media_feature`, `media_visibility`, `media_keep`, `media_suggest`,
  `media_suggestions`, `media_categories`, `media_edit`, `media_file_add`, `media_file_remove`,
  `media_takedowns`, `media_takedown` (the full forms are in the header of `src/relay/files.rs`).

## 5. Rules that must stay true

- **Nothing runs on the frame but drawing.** Every request goes through `spawn` and `poll`.
- **Nothing leaves the computer until the person presses Upload**, and it is cleaned on the device
  first; a file that could not be checked is asked about, never sent silently.
- **No token in an address.** The upload token rides in `X-Upload-Token`; a members-only file is
  fetched with a one-file ticket. Words shown never include the token (`hide_token`).
- **Nothing has its real name until it is complete** (downloads and fetches go through a part file).
- **The state belongs to one server and one person** (`sync_server`).
- **Your folders never touches the disk**: Remove only forgets the folder here, and Up never goes
  above the folder added.
- **Web mirrors native**, with the two deliberate differences in 2.9.

Pinned by the 21 test files in `src/gui/pages/files/` (for example `resumable_tests.rs` runs the
whole upload against a server simulated in memory, `panes_tests.rs`
`the_files_3d_view_keeps_its_close_button_inside_its_pane_at_every_size`, `places_tests.rs`,
`takedown_tests.rs`), `src/gui/widgets/file_views_tests.rs`, the relay's `files_*_tests.rs` and
`resumable_*_tests.rs`, the website's `scripts/tests/files-web*.test.js` and
`files-takedown-web.test.js`, and the snapshots `tests/snapshots/files*.png` and
`file_picker*.png`.

## 6. Limits and known gaps

- **Tiles and Content views are not built.** The operator, 2026-11-29: "Just like for the file
  browser how we should support tiles of different size, the detailed view, and whatever else
  Windows has." `file_views.rs` has List, Details and Pictures only (`view_names()`).
- **The person's own private files kept sealed on a server** belong in the red group but nothing
  of it is built, so nothing is listed (`places.rs` header).
- **Your folders marks files from a private record** (`media_from_here.json`), not from file
  fingerprints; the fingerprint phase is not built (PRIORITIES "Next for Media").
- **A button on its own line under the item's actions once stopped tests' clicks registering**
  (PRIORITIES "Next for Media", noted in the item_view.rs comment); worth a look.
- **No open BUG in docs/BUGS.md names the Files page** as of this date (the Files bugs found
  through 2026-12-08, such as BUG-250, BUG-264, BUG-275 and BUG-473, are fixed).
- A stale comment: `FilesState`'s doc says it is "kept in `GuiState::media`"; the field is
  `GuiState.tools.files`.

## 7. What is next

- **Tiles and Content views** for every picker and the page, "as data-driven views the pickers
  share" ([files-showcase.md](files-showcase.md), "The views, against Windows File Explorer").
- **Private files on a server, sealed** (the personal backup of
  [two-realities.md](two-realities.md)) in the red group, when built.
- **Fingerprints** so Your folders marks files already on a server by content, not by record
  (PRIORITIES "Next for Media").

## 8. Where to look

- `src/gui/pages/files.rs`: the page, its state, places, jobs and polling.
- `src/gui/pages/files/places.rs`, `panes.rs`, `list.rs`, `viewer.rs`, `item_view.rs`, `edit.rs`:
  the layout and an item.
- `src/gui/pages/files/add.rs`, `resumable.rs`, `upload_waits.rs`, `upload_cancel.rs`,
  `upload_run.rs`, `uploading.rs`, `publishing.rs`, `waiting.rs`: adding and uploading.
- `src/gui/pages/files/open.rs`, `ticket.rs`: playing and downloading.
- `src/gui/pages/files/app_folder.rs`, `your_folders.rs`, `from_here.rs`: the red places.
- `src/gui/pages/files/shared_files.rs`, `shared_upload_step.rs`: Shared files.
- `src/gui/pages/files/admin.rs`, `takedown.rs`, `filters.rs`, `tiles.rs`, `how.rs`, `kinds.rs`,
  `chat_card.rs`, `in_messages.rs`: the rest.
- `src/gui/pages/files/api.rs`, `api_items.rs`: the API client (requests, answers, the signer).
- `src/gui/widgets/file_browser.rs`, `file_views.rs`, `file_badge.rs`, `file_caution.rs`,
  `file_picker_memory.rs`: the file picker.
- `web/pages/files.html`, `web/pages/files-*.js`: the website's page.
- `src/relay/files.rs`, `files_edit.rs`, `files_counts.rs`, `files_page.rs`, `files_ticket.rs`,
  `files_takedown.rs`, `resumable.rs`, `storage/files.rs`: the server side.
