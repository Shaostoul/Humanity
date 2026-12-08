# A village pilot on phones: what would stop daily use, and what to build first

**Written 2026-11-30** from the code and the docs at v0.1576.0. Nothing here was checked on a
cheap phone: the only phone the docs name is the operator's OnePlus 9 Pro, and several phone
features are marked "waiting on the phone" in [platforms.md](platforms.md). Sizes and numbers below
were read or computed that day; where a claim needs a phone to prove, it says so.

**The situation.** A village in the Philippines may use HumanityOS's chat and other everyday tools
on their phones, in place of services they distrust, possibly with a server in Singapore or the
Philippines. Mostly cheap Android phones on prepaid mobile data, many people new to apps, some
iPhones (they use the website). English first; every word stays by key so a Filipino or Cebuano
translation is data later.

**The order, in the operator's words (2026-11-30):** "There's no info what the village wants. The
chat system is the top priority. Followed by a way to organize and vote. Then the marketplace. Then
we can consider money stuff." So this page ranks chat first and in the most detail (each gap a
buildable piece with its files), then organising and voting, then the market, and money last.

## In short

- **The foundation is good.** No sign-up (no email, no phone number), sealed direct messages,
  encrypted groups, a recovery phrase with recovery through trusted people, safe-by-default "who
  can reach me", rooms per server, mute at four levels, photos from the phone's own picker, an app
  that updates itself in smaller pieces, and a server that runs on the cheapest rented machine or a
  Raspberry Pi. The tester's path through the phone app is held at zero layout faults.
- **What would stop a village using it for chat every day, worst first:** messages do not reach a
  closed phone unless the person finds and turns on a setting; the app costs 169.6 MB to install
  and about 44 MB per update, and updates came about 1.2 times a day in November (about 1.1 GB in
  three weeks for a phone that took them all); the phone app cannot use the microphone at all (no
  calls), and voice messages exist in neither app; typing uses NativeActivity's basic key events;
  the phone's chat shows no list of people and there is no "add me" code; photos go at full size
  and load by themselves on mobile data; a direct message typed while the connection drops is
  refused rather than queued; and no cheap phone has run the app yet.
- **Organising and voting:** organisations exist (members, roles, invitations, delivery), but the
  shared calendar, announcements and decisions are later rungs. Today's voting is server-wide and
  weighs each vote by a trust score that a new villager barely has, so a village vote would not be
  one person, one vote.
- **The market** works on a phone (6 layout faults in the app, none on the website); payment stays
  outside the app. **Money** (the wallet is a Solana cryptocurrency wallet) is out of scope for the
  pilot.
- **The website is today's lighter door for prepaid phones**: about 3.3 MB on a first visit (about
  1 MB if the server compressed its scripts, which it does not today), browser calls that work, and
  Web Push. Native stays the product (CLAUDE.md, "Web MIRRORS native"); the website can carry the
  first weeks while the phone app's gaps close.

**Build first** (the chat pieces C1 to C8 below, in this order, the small ones in parallel):
messages to a closed phone (C1), the data diet (C2), calls in the phone app (C3), a sent mark and a
queue for direct messages (C8), people on the phone's chat and an "add me" code (C6), smaller photos
and Wi-Fi-only pictures (C7), the keyboard check (C5), then voice messages (C4). Beside them, the
plain-words safety page (F3), and the village's organisation features (O1, O2) once chat holds.

Sizes: **small** is one area of code, one increment. **Medium** is both apps or several modules, a
few increments. **Large** is a new subsystem or a platform change, several rungs.

## What already works (so it is not rebuilt)

| | What | Where |
|---|---|---|
| Identity | No sign-up; a Dilithium3 key on the device; the 24-word recovery phrase, numbered as typed; Restore from recovery phrase; recovery through trusted people (2 to 10 friends hold pieces); the key remembered through Android's key store | `src/gui/pages/main_menu.rs`, [recovery-through-trusted-people.md](recovery-through-trusted-people.md), `crates/humanity-core/src/platform/key_wrap.rs` |
| Direct messages | Sealed-sender v2, the server stores them by recipient only, for 30 days by default | `src/net/dm_pq.rs`, `web/chat/chat-dms.js`, `src/relay/storage/dms.rs` |
| Groups | Encrypted P2P groups in both apps | `src/gui/pages/chat/p2p_groups.rs`, `web/chat/chat-groups-p2p.js` |
| Rooms | #global, #announcements, #local, #feedback per server; who reads and who posts per room; "Sending...", "Not sent" with why | `data/server/default_channels.json`, `src/gui/pages/chat/line_limit.rs` |
| Reading | Replies, reactions, pins, emoji pictures, room search (the server's full-text index), unread marks, typing marks in rooms | `src/gui/pages/chat/modals.rs`, `src/relay/storage/pins.rs` |
| Muting and notices | Mute a server, room, conversation or everything; room levels; quiet hours; who a notice names; locked-screen notices show nothing on a phone with a screen lock | `src/notifications/`, [notifications.md](notifications.md) |
| Safety | Who can reach me (messages from friends by default), Block, reports with signed evidence, emergency numbers by country, the protected setup | [blocking-and-safe-mode.md](blocking-and-safe-mode.md) |
| Photos and files | Attach opens Android's own picker, several at once; location data stripped from uploads; a non-friend's picture waits for a tap | `src/gui/pages/chat/attach_android.rs`, `src/gui/pages/chat/attach_view.rs` |
| The phone app | Pages-only start (first frame in under a second on the PC's phone preview), drawing only on change (no frames while idle), every control at least 44 points, the keyboard never covers the box being typed in | [android/README.md](../../android/README.md), [phone-tester-path.md](phone-tester-path.md) |
| Updates | The app updates itself; only what changed (S1 to S4); waits for Wi-Fi unless the person allows mobile data; resumes a stopped download | [platforms.md](platforms.md) rung A2 |
| A server | One 46 MB program; about 1% of one core and 80 MB of memory with a handful of people; continuous backup set up in the app; a release follower keeps it current | [SELF-HOSTING.md](../admin/SELF-HOSTING.md), [continuous-backup.md](../admin/continuous-backup.md) |

## 1. Chat (the top priority)

Ranked by how much each stops a person using it as their everyday chat.

### C1. Messages do not reach a closed phone unless the person turns a setting on (medium)

- **Exists.** Rung A4: Settings, Notifications, **Stay connected while HumanityOS is closed**
  starts a foreground service that keeps the connection open (`android/java/.../ChatService.java`,
  `src/notifications/stay_connected.rs`, the notices in `android/java/.../Notices.java`). The same
  notice rules as the desktop (`src/notifications/decide.rs`). The website has Web Push
  (`web/shared/sw.js`, `src/relay/push_send.rs`); the server pushes only to a person with no socket
  open. Built 2026-11-20, "waiting on the phone".
- **Missing.** It is OFF by default and the first run does not offer it (the setting lives only in
  `src/gui/pages/settings/notifications.rs`), so a new person gets nothing while the app is closed
  and will not know why. A tap on a notice opens the app, not the conversation (`Notices.openApp`).
  No wake lock. Nothing in the app or the docs deals with phone makers' battery savers, which can
  stop a background service even when Android would not; nothing asks for the battery exemption or
  says how to give it. On iPhone, Web Push arrives only for a site added to the home screen
  (Apple's rule, notifications.md section 10), and nothing walks a person through adding it.
- **Pieces.** (a) On a phone, the first run asks "Get messages while HumanityOS is closed?" with
  the cost in words (a notice stays in the bar, some battery), next to the existing step in
  `main_menu.rs`; small. (b) A tap opens that conversation: an extra on the intent in `Notices.java`
  read at start in `src/android.rs`; small. (c) Settings, Notifications says when the phone's battery
  saver may stop the service (`PowerManager.isIgnoringBatteryOptimizations` in a Java class) and how
  to exempt HumanityOS; small. (d) A website card for iPhone: "Add to Home Screen to get notices",
  where notifications are turned on; small. (e) Measure on a cheap phone how long the service lives
  with the screen off. UnifiedPush stays the later battery-saving choice (platforms.md, A4).

### C2. The app is heavy on prepaid data: install, updates and the website (medium overall)

- **Exists.** The release v0.1576.0 (read from GitHub 2026-11-30): `HumanityOS-android-arm64.apk`
  169,556,171 bytes; the smaller update's APK 43,307,692 bytes plus the files that changed
  (`src/updater/`, platforms.md "Smaller updates"). An install by itself waits for Wi-Fi; on mobile
  data the line offers the update with its size.
- **Missing.** (a) **Pace.** 26 releases came between 2026-11-09 and 2026-11-29, and every release
  in platforms.md's measurement changed the program, so a phone that takes every update downloads
  about 26 x 44 MB, about 1.1 GB in three weeks. People without Wi-Fi at home either pay that or fall
  behind and see the offer daily. There is no slower choice for phones. (b) **First install.** The
  two map packs are 82.6 MB of the 169.6 MB and never changed in nine releases; S8 (fetch them when
  the Maps page first needs them) is not built. S6 (a binary delta of the program) is not built.
  (c) **The website.** The chat page and its 104 files are about 2.6 MB, plus the 740 KB English word
  file `web/shared/i18n-en.js` that `shell.js` loads (computed from the files, 2026-11-30). Served
  uncompressed: a request with `Accept-Encoding: gzip` for `/chat/app.js` on united-humanity.us
  that day came back 197,290 bytes with no `Content-Encoding`, and the repo's nginx config
  (`scripts/nginx/humanity.conf`) turns no compression on. Compressed, the same files are about
  1.0 MB.
- **Pieces.** (a) A slower update pace for phones on mobile data, for example "offer a program
  update at most once a week unless the release is marked as a security fix", in `src/updater.rs`
  and `src/updater/phone.rs` (the updater agent's lane this wave); small to medium, and the pace is
  the operator's call (question 2). (b) S8, optional map packs; small to medium. (c) Compression for
  scripts, styles and JSON in nginx (`gzip_types`, or files compressed ahead of time), safe and
  reversible server work; small. (d) S6, the program as a delta; large.

### C3. Calls do not work in the phone app (medium)

- **Exists.** One-to-one calls with camera on the website (`web/chat/chat-voice-calls.js`,
  `chat-voice-webrtc.js`) and voice rooms in both apps; live voice on the desktop
  (`src/net/voice.rs`, cpal and Opus); calls carried through the server's own forwarder on UDP
  3478, opened on both live servers ([call-forwarder.md](../admin/call-forwarder.md)).
- **Missing.** `android/AndroidManifest.xml` asks for no `RECORD_AUDIO` (and no `CAMERA`), and
  nothing in the repo asks for either, so the phone app cannot capture the microphone: a call or a
  voice room joined from the app cannot carry the person's voice. The phone's list of what it lacks
  (`crates/humanity-core/src/platform/device.rs`) names only the 3D world and launching programs,
  so the screen does not say so. Calls use UDP only; a network that blocks UDP cannot call.
- **Pieces.** (a) Until calls work, add the microphone to `device.rs`'s list so the call buttons say
  plainly what is missing and point at the website; small. (b) The permission in the manifest, the
  runtime request through a small Java class (as `Notices.java` asks for notices), and cpal's
  AAudio capture proven on a phone; medium. (c) The camera for video calls; medium, after (b).

### C4. No voice messages in either app (medium to large)

- **Status (2026-12-08): rung 1 built in both apps** ([voice-messages.md](voice-messages.md)):
  hold, slide or tap to record in a direct message or a group, Ogg Opus at 12 or 16 kbit/s sealed as
  a private file, the player row, the `voice_message` reach row enforced by the relay and the
  recipient's app, the phone's microphone card. What only a phone proves (Android's question, the
  echo-cancelling source, the feel of hold and slide) is listed in that doc's section 5, for the
  operator's adb session.
- **Exists (before 2026-12-08).** The reach rules already reserve the kind: "`voice_message` (no voice messages exist
  yet)" ([blocking-and-safe-mode.md](blocking-and-safe-mode.md), the kinds the relay enforces).
  Sealed file attachments in direct messages and groups (`src/gui/pages/chat/attach_send.rs`,
  `attach_view.rs`), Opus in the desktop (`unsafe-libopus`).
- **Missing.** Recording (hold to record, release to send), encoding small (Opus at a speech
  bitrate of 8 to 16 kbit/s is 60 to 120 KB a minute), sending as a sealed attachment, and a player row with a
  play button and its length, in both apps. On the phone it needs C3's microphone first.
- **Pieces.** The record-and-send row in the composer (`src/gui/pages/chat/composer.rs` and the
  phone composer), the attachment kind, the player row, the website twin
  (`MediaRecorder` in `web/chat/`), and the reach kind wired; medium to large.

### C5. Typing on the phone uses basic key events (check small, fix medium to large)

- **Exists.** The keyboard comes up, and the box being typed in stays above it
  (`src/gui/visible_area.rs`, `android/java/.../VisibleArea.java`, BUG-407).
- **Missing.** platforms.md, A1, still to do: "the on-screen keyboard is NativeActivity's (basic key
  events: GameActivity's full text input needs Java code and Gradle, a later step)". A chat app lives
  on its keyboard. Whether word suggestions, swipe typing, voice typing, the keyboard's emoji and
  letters like ñ arrive through basic key events is not written down anywhere; only a phone shows
  it. Pasting a picture from the clipboard does not work on a phone (android/README.md).
- **Pieces.** (a) Check each of those on a phone and record it in android/README.md; small. (b) If
  they fail: full text input through GameActivity (winit's `android-game-activity`) or a Java input
  connection of our own; medium to large, and it touches the "no Gradle" build (`android/build-apk.sh`).

### C6. Finding and adding people in the village (medium)

- **Exists.** On the desktop, the people column lists Friends and the server's Members
  (`src/gui/pages/chat/right_panel.rs`). The Directory page (the desktop's Identity page) is in the
  phone's menu. A stranger's message is refused with "send a contact request" (5 a day), which the
  other person accepts or ignores. Groups invite by a 7-day ticket (`p2p_groups.rs`
  `mint_and_copy_p2p_invite`). The only QR code is for moving your own identity to another device
  (`src/gui/pages/settings.rs`).
- **Missing.** On a phone the chat's people column is not shown at all ("The people column is not
  shown on a phone yet", `src/gui/pages/chat/phone.rs`), so the chat offers no way to see who is on
  the village server. No "add me" code or link on a profile; the phone app has no camera to scan
  one. A group invitation is a ticket to copy, send and paste, which a person new to apps will not
  follow. The planned People page (`data/gui/navigation.json`, item `people`) is not built.
- **Pieces.** (a) A People button in the phone's chat header (`src/gui/pages/chat/phone_header.rs`)
  that opens the existing people column as a full-screen list; small to medium. (b) "Show my code" on
  the profile: a QR and a link that open that person's card with Follow and Message (the QR painter
  exists in `settings.rs`); medium with scanning (needs C3's camera permission), small as a link.
  (c) Invite to a group from the person's card, sent as the sealed message it already is, with Join
  as a button in the receiver's conversation; small to medium.

### C7. Photos cost the sender and every friend full size (small to medium)

- **Exists.** Upload limits per server; metadata stripping; non-friends' pictures wait for a tap
  (`attach_view.rs`).
- **Missing.** No step shrinks a picture before it is sent (nothing in `attach_step.rs`,
  `attach_send.rs` or the website's `chat-file-transfer.js` resizes), so a phone camera's photo goes
  at its full size, and each friend downloads it. A friend's picture loads by itself on any network;
  no setting says "pictures on Wi-Fi only".
- **Pieces.** (a) Send pictures at a phone-sized resolution by default, with "send the original" as
  a choice, in both apps; small to medium. (b) "Load pictures by themselves: always, on Wi-Fi only,
  never" in Settings, using the metered check the updater already has (`UpdateInstall.metered`);
  small.

### C8. A direct message typed while the connection drops is refused, and none shows it was sent (small, then medium)

- **Exists.** A room line shows "Sending...", then posted, or "Not sent" with why, and "Not
  confirmed by the server yet" after 20 s. The server already answers a direct message put that
  carries a `ref` with `dm_put_ok` once it is in the mailbox (`src/relay/handlers/dm_answer.rs`), but
  only friendship passes use it (`src/engine/put_answer.rs`).
- **Missing.** With no connection the app refuses the send: "Not connected; DM not sent."
  (`src/gui/pages/chat.rs`, the send path) and keeps the words in the box; no outbox sends them when
  the connection returns. A direct message row shows no "sent" mark. No delivered or read marks
  ("neither exists globally yet", [per-person-controls.md](per-person-controls.md)).
- **Pieces.** (a) Carry a `ref` on every direct message put and show a sent mark when `dm_put_ok`
  comes back, "not sent, tap to retry" on a refusal or 30 s of silence; small. (b) An outbox: words
  sent while offline wait in the device's sealed store, marked "waiting to send", and go when the
  connection returns, in both apps; medium. (c) Delivered and read marks are a privacy choice
  (question 7); medium.

### C9. No cheap phone has run the app, and one failure would show no words (medium)

- **Exists.** The build targets Android 8.0 and later, arm64 only (`android/build-apk.sh`:
  `MIN_SDK=26`, `ABI=arm64-v8a`); the pages-only start; drawing only on change.
- **Missing.** On Android the GPU is asked for through Vulkan only (`src/renderer/mod.rs`, the
  backends) with wgpu's standard limits (`src/renderer/pages_gpu.rs`), and a phone whose driver
  offers no fitting adapter stops at `.expect("No suitable GPU adapter found")` with nothing on the
  screen, against the rule that a person is told what their hardware cannot run. Memory use on a
  2 to 3 GB phone is not measured. Storage after the first start is roughly 450 MB by platforms.md's
  sizes (the APK Android keeps, 169.6 MB; the program unpacked, 124.6 MB, since the manifest sets
  `extractNativeLibs="true"`; the page files, 160.1 MB). A phone whose Android is 32-bit cannot
  install an arm64-only APK.
- **Pieces.** (a) Run the APK on a cheap phone (whatever the village has) and record start time,
  memory and storage; small, but it needs the phone. (b) A GL fallback for the pages, and words on
  screen when no adapter fits; medium. (c) A lighter phone program (leaving out game code a phone
  never runs); large, later.

### C10. Joining the village server, and the first minutes (small to medium)

- **Exists.** The walk-through for "Install unknown apps" and Play Protect's warning
  ([android/README.md](../../android/README.md)); the website's Download page offers the APK when a
  release carries it; the first-run steps held at zero phone faults ([phone-tester-path.md](phone-tester-path.md)).
- **Missing.** The phone app opens no links: the manifest's only intent filter is the launcher, so a
  link to the village server opens the browser, and the server step needs its address typed by hand
  (an empty box means united-humanity.us). No language choice in the first run (it matters once a
  translation exists). Google's developer verification goes global in 2027: after that an app from
  an unregistered developer installs only through a one-time "advanced flow" with a 24-hour wait, or
  ADB; a free Limited Distribution account covers up to 50 authorized devices
  ([the distribution finding](../reference/findings/2026-11-14-app-distribution-costs.md), section
  4.2; rung A3 in platforms.md). A village of a few hundred phones is past 50 (question 5).
- **Pieces.** (a) A join link (`https://<server>/join`) that the app opens through an App Links
  intent filter and that pre-fills the server step, with the same page on the website for iPhones;
  small to medium. (b) The language choice as the first-run's first line; small.

### C11. A lost, broken or second phone (small for words, medium for scanning)

- **Exists.** Restore from the 24 words; recovery through trusted people (a good fit for a village:
  neighbours hold the pieces); the website can scan a device-link QR with the camera on Android
  Chrome (`web/chat/chat-profile.js` `scanQrWithCamera`), not on iPhone Safari.
- **Missing.** The phone app cannot scan (no camera), so a second phone means typing 24 words. The
  server keeps direct messages for 30 days by default (`dm_mailbox_ttl_days`, `src/relay/storage/dms.rs`);
  older history lives only on the lost phone, and after forward secrecy it comes back only by
  transfer from another device or the encrypted backup ([dm-forward-secrecy.md](dm-forward-secrecy.md)).
  Uninstalling the app deletes the identity (android/README.md). On the website, the answer to the
  request for lasting storage goes only to the console (`web/chat/crypto.js`
  `requestPersistentStorage`), so a person whose browser may clear it is not told.
- **Pieces.** (a) The words, on the recovery phrase step and in F3: what a lost phone keeps and
  loses; small. (b) Say on the website when lasting storage was refused; small. (c) Scanning in the
  app, after C3's camera; medium.
- **Built 2026-12-08: (a) and (b).** (a) The first run's recovery phrase step in both apps
  (`src/gui/pages/main_menu.rs` `draw_step_identity`, `web/chat/chat-onboarding.js` step 1) says
  the 24 words bring back the account and the direct messages the server still holds (30 days
  unless it sets another), that older ones lived only on the device, and that deleting the app's
  data (an uninstall on a phone, clearing the browser's data on the website) deletes the key. F3's
  short Library page does not exist yet, so the same words went into the Library's "Unfinished
  software" (`docs/user/rights/unfinished_software.md`, the list of what can go wrong) and "How
  your privacy is built" (the things it cannot control); F3's page, when written, takes them
  from there. A test holds that the days the words name are the relay's own default. (b) When
  `navigator.storage.persist()` says no, or the browser cannot be asked, a card above the chat's
  messages says what that means and what to do; "Got it" is remembered in that browser
  (`web/chat/chat-storage-card.js`, `scripts/tests/storage-card-web.test.js`). (c) stays open.

### C12. Searching inside direct messages and groups (medium)

Room search goes to the server (`GET /api/search`).
Direct messages and groups are sealed, so the server cannot search them, and no search over the
device's own store exists. A search over the local DM store (`src/net/dm_store.rs`) and the group
logs, in both apps; medium.

**Built 2026-12-08, both apps.** One search with three choices: this conversation, all my private
conversations (every direct message on the device, the scratch pad, the group that is open), and
in a room only, the room on its server (sent only when its button is pressed). The private choices
read the device's own decrypted store and send nothing (tested with every way out made to throw,
and by a scan of the code). Matching is a normalised substring match on letter edges, shared by
both apps and held to one set of cases (`crates/humanity-core/src/text_find.rs`,
`web/shared/text-find.js`, `tests/fixtures/text-find-cases.json`): case and accents ignored by
choice, Thai, Chinese and Japanese found without spaces. Choosing a result opens the conversation
at that message. The search runs a slice at a time (50,000 messages, measured in the tests) and
reuses results only while the question and the store's version hold, never with reuse turned off.
Native `src/gui/pages/chat/local_search.rs`, `search_dialog.rs`; web `web/chat/chat-local-search.js`.
Not searched: a group other than the open one (its lines are fetched and opened only when it is
opened, and search must not open anything new), and a room's history beyond what is loaded (the
server choice covers it). Needs a phone to prove: the feel of typing a Thai or Chinese query on a
phone keyboard, and the time on a cheap phone's processor.

## 2. Organising and voting (second)

### O1. A village vote is not one person, one vote (large)

- **Exists.** Signed proposals and votes in both apps (`src/gui/pages/governance.rs`,
  `web/pages/governance.html`, `src/relay/api_v2_governance.rs`), nine proposal types as data
  (`data/governance/proposal_types.ron`), quorum and pass threshold per type, scheduled re-votes
  ([scheduled-revotes.md](scheduled-revotes.md)). Governance has no phone layout faults.
- **Missing.** "Vote weight is the voter's trust score at vote time, capped at 0.95"
  (`src/relay/storage/governance.rs`). The score is built from credentials, vouches, activity,
  account age, market activity and reputation (`data/identity/trust_weights.ron`, where economic
  stake is to include a Solana stake in a later phase), so a new villager's vote counts for little.
  The electorate is every member of the server (`member_total`), and anyone can make another key
  with no sign-up, so the server alone cannot say who is a villager.
- **Pieces.** Organisation decisions, rung 6 of [organisations.md](organisations.md): a proposal
  scoped to an organisation, its roster as the electorate, one vote each, the result checkable by
  every member; large. Question 8.

### O2. The organisation tools a village would use next (medium each)

- **Exists.** Organisations rungs 1 and 2 in both apps: members, roles, invitations the invitee
  signs, a private directory, a signed audit log, changes delivered to every member as sealed
  messages (`src/gui/pages/orgs.rs`, `web/pages/orgs-app.js`, `crates/humanity-protocol/src/org.rs`).
  No phone layout faults. Tasks: your own and the server's board, and tasks shared with people you
  choose ([tasks.md](tasks.md)). The #announcements room per server, for moderators.
- **Missing.** Rung 3: a shared calendar with RSVP and reminders, announcements for an
  organisation, and a group chat for its members. Rung 4: sign-ups and surveys. Rung 5: shared
  folders and organisation tasks. The Calendar page is private only (`src/gui/pages/calendar.rs`;
  the website keeps events in browser storage) and has the most phone faults of any page, 63
  (`tests/fixtures/phone-path-budget.txt`).
- **Pieces.** Rung 3 first (calendar, announcements, members' chat); medium to large. The Calendar
  page's phone faults; small to medium.

## 3. The market (third)

- **Exists.** Listings with up to five pictures, search, reviews, seller profiles, sealed
  "Message seller", trades both people confirm (`src/gui/pages/market.rs`, `web/pages/market-app.js`,
  `src/relay/storage/marketplace.rs`). Price, payment methods and place are free text, which suits
  "50 pesos a kilo, cash or by phone". The website's Market has no phone fault; the app's has 6.
- **Missing.** The app's 6 phone faults; listing pictures shrunk before upload and loaded on Wi-Fi
  only (the same work as C7); a "near me" or "in this village" filter is the place field searched as
  text. Small to medium.

## 4. Money (last, briefly)

The Wallet page is a Solana cryptocurrency wallet (swaps, staking, NFTs; FEATURES "Wallet and
Funding"); the market records a sale and moves no money. Neither replaces a local money service.
Anything that moves money carries laws and platform rules (iPhone apps from an individual may not
carry the wallet, platforms.md), so it starts with a dated finding
([findings README](../reference/findings/README.md)), after chat, organising and the market.

## 5. Under everything

### F1. Language (medium for the tooling; the translation is volunteer work)

- **Exists.** Every word by key: `data/i18n/en.json` holds 9,448 strings, about 88,000 words. A
  language falls back to English key by key; a new `data/i18n/<code>.json` loads with no code change
  (`crates/humanity-core/src/i18n.rs`, `web/shared/i18n.js`); Settings has a Language choice in both
  apps ([ui-system.md](ui-system.md), "Words"). `es`, `fr`, `ja` and `zh` are 37-string starts.
- **Missing.** 2,324 strings in the app and 3,793 on the website are still written in code
  (`tests/i18n_literal_budget.txt`, `scripts/tests/fixtures/i18n-web-budget.txt`); the largest on
  the chat path are `src/gui/pages/settings.rs` (241), `chat/modals.rs` (71, the search and pins
  dialogs) and `settings/recovery.rs` (62). The glossary (`data/glossary.json`) and the Library are
  English only. The everyday pages alone are roughly 2,300 strings and 19,000 words (counted by
  namespace from en.json, 2026-11-30). There is no help for a translator: no list of untranslated
  keys by page, no context or screenshot for a key, no way to suggest a translation from inside
  the app, no review step. Plurals are one and other only (`tn`).
- **Pieces.** Bring the chat path's remaining words to keys; a translator's view (a page that lists
  a language's missing keys for the everyday pages with the English beside them and where each
  shows, writing a `<code>.json` to share); then a volunteer; medium.

### F2. A server for the village (small, mostly operations)

- **What it takes.** The measured needs (SELF-HOSTING.md, 2026-11-28, with a handful of people):
  1 core at about 1%, the relay about 80 MB of memory, 512 MB at least and 1 GB comfortable, 16 to
  20 GB of disk; the program is 46,464,608 bytes (`HumanityOS-relay-linux-x64`, v0.1576.0).
  `scripts/provision-vps.sh` builds it from bare Debian with the domain and a mail address in
  `node.env`; the call port needs `HUMANITY_OPEN_CALL_PORT=1`; the owner claims the server with a
  code from its log, once. A Raspberry Pi 4 or 5 also works (SELF-HOSTING.md).
- **Not measured.** Nothing in the repo measures a few hundred people: memory, database growth,
  and bandwidth, where calls weigh most (every call's sound passes through the forwarder), then
  pictures. A load test against a local relay (127.0.0.1) with a few hundred signed-in clients;
  small.
- **Joining the other servers.** Links are trust tier 2, set by both operators; shared rooms only,
  direct messages are not federated ([federation-activation.md](federation-activation.md)). A server
  run by someone other than the operator is a third-party peer, Phase 4, not opened yet, and its
  bans would count in shared rooms (the "Before Phase 4" decision). Question 3.
- **Backups.** Continuous backup is set up in Server Settings, ADMIN, Backups, to a disk, a bucket
  or another trusted server; a restore is a shell step on purpose; carry `backup.key` and
  `erased-accounts.key` with the database.
- **From a phone.** Moderation, channels, invites, federation trust, backups and the Admin map are
  in Server Settings on the phone app (5 layout faults left) and the website's admin page. Setting
  the server up and restoring it need a shell once.

### F3. Telling people plainly what is protected (small)

What the apps protect: direct messages and groups are sealed and the server keeps only a
recipient-only mailbox, 30 days by default; no email, phone number or password is held anywhere; a notice on a locked
phone (with a PIN, pattern or password) shows nothing; a stranger cannot message you until you
accept; location data is stripped from uploads.

What a person must be told, in the first run and a short Library page (the long version is
[how your privacy is built](../outreach/how_your_privacy_is_built.md)):

- **Rooms are not sealed.** The server and its admins can read every room line; a room open to
  Anyone is readable on the web and may be shared with linked servers.
- **The server knows some things at the moment you send:** who you are, whom a sealed message is
  for, and your phone's network address. It does not write that down, but a server changed to do
  so could. So who runs the village server matters as much as the code.
- **The recovery phrase is the account.** Lose the phone and the paper and the account is gone,
  unless trusted people hold pieces. A lost phone loses direct messages older than the server's
  30 days.
- **A shared phone is a shared account** unless the key is locked with a passphrase or PIN; a phone
  locked only by a swipe shows every notice whole.
- **Who sent a bug report** is seen by the server's admins and moderators.

## Questions only the operator can answer

1. **Which door do people use in the first weeks: the phone app or the website?** Recommendation:
   the website (added to the home screen) for people on prepaid data only, the app for anyone with
   Wi-Fi, while C1 to C3 close; native stays the product.
2. **How often should a phone on mobile data be offered an update?** Recommendation: at most one
   program update a week on mobile data, any security fix at once, with the person able to choose
   "every release"; Wi-Fi keeps every release.
3. **Who runs and owns the village server, and does it link to united-humanity.us?**
   Recommendation: you hold the owner role at first, with a named village successor (the owner
   hands it on in Server Settings) and two or three village moderators; link it at tier 2 as your
   own server, sharing #global and #feedback, with #local kept to the village.
4. **Singapore or the Philippines for the server?** Recommendation: decide after the dated legal
   findings of this wave (phlaw's, in `docs/reference/findings/`); technically either works, and a
   server in the region shortens every call that passes through its forwarder.
5. **How do people install the app after Google's verification goes global in 2027?** The choices:
   a free Limited Distribution registration (up to 50 authorized phones, rung A3), each person
   going through the one-time advanced flow with its 24-hour wait, the website, or the paid Full
   Distribution registration. Recommendation: the free registration for the first 50 phones and the
   website for everyone past them, until you decide otherwise.
6. **Should Stay connected be offered in the first run on a phone?** Recommendation: yes, asked
   once in plain words (a notice stays in the bar, some battery), still off unless chosen.
7. **Delivered and read marks?** Recommendation: a "sent" mark for everyone now (C8a); read marks
   later, off by default, shown only between two people who both turned them on.
8. **Should a village decide by one member, one vote among an organisation's members?**
   Recommendation: yes, through organisation decisions (O1); leave the server-wide trust-weighted
   vote as it is, and keep money (a Solana stake) out of any village vote.
9. **Should the server's default "who can reach me" stay Friends on a village server?**
   Recommendation: keep Friends (safe by default) and make adding a friend one step (C6), rather
   than a new "anyone on this server" level that lets every stranger on a shared server in.
10. **Is there a Tagalog or Cebuano volunteer?** Recommendation: English first; build the
    translator's view (F1) once C1 to C8 are in, so a volunteer has a page to work from.
