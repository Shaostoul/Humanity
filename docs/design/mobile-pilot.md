# A village pilot on phones: what would stop daily use, and what to build first

**Written 2026-11-30** from the code and the docs at v0.1576.0. Nothing here was checked on a
cheap phone: the only phone the docs name is the operator's OnePlus 9 Pro, and several phone
features were marked "waiting on the phone" in [platforms.md](platforms.md) then. Sizes and numbers below
were read or computed that day; where a claim needs a phone to prove, it says so.

**Status updated 2026-12-08** from the code, the git log and the journal at v0.1589.0 (main a few
commits past it). Each gap below ends with a dated line saying what was built, with its files and
commit, and what is still missing. The older Exists, Missing and Pieces lines stay as the
2026-11-30 record, marked "(now built: ...)" or "(now: ...)" where a sentence no longer holds.
Voice messages (C4) and the private search (C12, C11 (a) and (b)) are on main but came after
v0.1589.0, so no release carries them yet.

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
- **What would stop a village using it for chat every day, worst first (2026-11-30):** messages do
  not reach a closed phone unless the person finds and turns on a setting; the app costs 169.6 MB to
  install and about 44 MB per update, and updates came about 1.2 times a day in November (about 1.1
  GB in three weeks for a phone that took them all); the phone app cannot use the microphone at all
  (no calls), and voice messages exist in neither app; typing uses NativeActivity's basic key
  events; the phone's chat shows no list of people and there is no "add me" code; photos go at full
  size and load by themselves on mobile data; a direct message typed while the connection drops is
  refused rather than queued; and no cheap phone has run the app yet. **By 2026-12-08 most of that
  list is built:** the first run offers staying connected (still off unless chosen); every phone
  update again downloads only what changed (at v0.1589.0 the APK is 189.1 MB, an update 50.5 MB plus
  the files that changed; a slower pace on mobile data waits, by the operator's choice); the phone
  app makes calls, asking for the microphone when a call starts; voice messages exist in both apps;
  the keyboard types through the app's own text connection (swipe typing, suggestions, emoji);
  People and My code are on the phone's chat; pictures go at phone size and wait for a tap on mobile
  data; a message typed offline waits in an outbox; and (later on 2026-12-08) the phone app scans a
  My code or a device-link code with its camera, asked for when Scan is tapped. **Still standing:**
  no cheap phone has run the app, and most of these fixes, the camera's first of all, are proven only
  once the operator's phone session runs.
- **Organising and voting:** organisations exist (members, roles, invitations, delivery), but the
  shared calendar, announcements and decisions are later rungs. Today's voting is server-wide and
  weighs each vote by a trust score that a new villager barely has, so a village vote would not be
  one person, one vote. **2026-12-08:** the operator chose one member, one vote with no money in it
  (2026-11-30, question 8); organisation decisions are being designed and reviewed, not built (O1).
- **The market** works on a phone (6 layout faults in the app, none on the website); payment stays
  outside the app. **Money** is out of scope for the
  pilot.
- **The website is today's lighter door for prepaid phones**: about 3.3 MB on a first visit when
  this was written, about 1 MB since both servers began compressing scripts and styles on
  2026-11-30 (C2 (c)), browser calls that work, and Web Push. Native stays the product (CLAUDE.md,
  "Web MIRRORS native"); the website can carry the first weeks while the phone app's gaps close.

**Build first: where it stands on 2026-12-08.** The order set on 2026-11-30 was the chat pieces
C1 to C8, the small ones in parallel: messages to a closed phone (C1), the data diet (C2), calls in
the phone app (C3), a sent mark and a queue for direct messages (C8), people on the phone's chat
and an "add me" code (C6), smaller photos and Wi-Fi-only pictures (C7), the keyboard check (C5),
then voice messages (C4); beside them the plain-words safety page (F3), and the village's
organisation features (O1, O2) once chat holds. **Done since, in that order:** C1 (a) to (d), C2
(c), C3 (a) and (b), C8 (a) and (b), C6 (a) to (c), C7 (a) and (b), C5 (b) (after the operator's own
check found swipe typing and emoji failing) and C4's first rung; beside them C9 (b), C10 (a) and
(b), C11 (a) to (c), C12, F3's page, and C2 (b) (2026-12-09). **What remains, in the same order:**

1. **The operator's phone session** (his phone on USB with `adb logcat`; PRIORITIES TIER 0 item 1
   already puts it next): C1's notice tap and battery list, C3's echo-cancelling source and the
   chirp, C5 (a) again on the new keyboard connection (swipe, suggestions, voice typing, emoji, ñ),
   and C4's checks (voice-messages.md section 5). Small, but only a phone can do it. C1 (e) and C9
   (a) need a cheap phone like the village's.
2. **C2:** (b) the map packs fetched when Maps first needs them is built (2026-12-09, below: the
   next APK about 106.5 MB instead of 189.1 MB); (d) the program as a delta, large; (a) the slower pace on mobile data waits for the operator (question 2: not
   while he is the only person using the app).
3. **C3 (c)'s camera for VIDEO calls,** medium (the camera for scanning codes is built: C6 (b), C11
   (c), awaiting the phone session). Calls over TLS on port 443 for networks that block UDP are built
   (2026-12-08, C3's status below) and live on united-humanity.us since 2026-12-09; public.guide
   gets them with the next release (call-forwarder.md, "Calls over TLS on port 443").
4. **C8 (c), delivered and read marks,** medium, only if the operator wants them (question 7).
5. (Done 2026-12-08: **C10 (b)**, the language step that opens the first run in both apps, and
   **F3**, the plain-words page, linked from the first run and Settings > Safety in both apps.
   What is left of them: the web guide's own steps still carry English written in the code, so a
   chosen language changes only the words that come by key; and a phone check of the language
   step on the operator's phone.)
6. **O1, organisation decisions,** large, in design review; then **O2**'s rung 3 (calendar,
   announcements, a members' chat), medium to large, and the Calendar page's 73 phone faults, small
   to medium.
7. Then the market's 6 phone faults and listing pictures at phone size (small to medium), F1's
   translator's view (medium), F2's load test (small), C9 (c)'s lighter phone program (large,
   later), and servers run by other people (question 3).

Sizes: **small** is one area of code, one increment. **Medium** is both apps or several modules, a
few increments. **Large** is a new subsystem or a platform change, several rungs.

## What already works (so it is not rebuilt)

| | What | Where |
|---|---|---|
| Identity | No sign-up; a Dilithium3 key on the device; the 24-word recovery phrase, numbered as typed; Restore from recovery phrase; recovery through trusted people (2 to 10 friends hold pieces); the key remembered through Android's key store | `src/gui/pages/title.rs`, [recovery-through-trusted-people.md](recovery-through-trusted-people.md), `crates/humanity-core/src/platform/key_wrap.rs` |
| Direct messages | Sealed-sender v2, the server stores them by recipient only, for 30 days by default | `src/net/dm_pq.rs`, `web/chat/chat-dms.js`, `src/relay/storage/dms.rs` |
| Groups | Encrypted P2P groups in both apps | `src/gui/pages/chat/p2p_groups.rs`, `web/chat/chat-groups-p2p.js` |
| Rooms | #global, #announcements, #local, #feedback per server; who reads and who posts per room; "Sending...", "Not sent" with why | `data/server/default_channels.json`, `src/gui/pages/chat/line_limit.rs` |
| Reading | Replies, reactions, pins, emoji pictures, room search (the server's full-text index), unread marks, typing marks in rooms | `src/gui/pages/chat/modals.rs`, `src/relay/storage/pins.rs` |
| Muting and notices | Mute a server, room, conversation or everything; room levels; quiet hours; who a notice names; locked-screen notices show nothing on a phone with a screen lock (now: a line naming nobody, "Something new arrived", on by default since 2026-12-01) | `src/notifications/`, [notifications.md](notifications.md) |
| Safety | Who can reach me (messages from friends by default), Block, reports with signed evidence, emergency numbers by country, the protected setup | [blocking-and-safe-mode.md](blocking-and-safe-mode.md) |
| Photos and files | Attach opens Android's own picker, several at once; location data stripped from uploads; a non-friend's picture waits for a tap | `src/gui/pages/chat/attach_android.rs`, `src/gui/pages/chat/attach_view.rs` |
| The phone app | Pages-only start (first frame in under a second on the PC's phone preview), drawing only on change (no frames while idle), every control at least 44 points, the keyboard never covers the box being typed in | [android/README.md](../../android/README.md), [phone-tester-path.md](phone-tester-path.md) |
| Updates | The app updates itself; only what changed (S1 to S4); waits for Wi-Fi unless the person allows mobile data; resumes a stopped download | [platforms.md](platforms.md) rung A2 |
| A server | One 46 MB program; about 1% of one core and 80 MB of memory with a handful of people; continuous backup set up in the app; a release follower keeps it current | [SELF-HOSTING.md](../admin/SELF-HOSTING.md), [continuous-backup.md](../admin/continuous-backup.md) |

This table is the 2026-11-30 record; what was built after that is in each gap's dated line below.

## 1. Chat (the top priority)

Ranked by how much each stops a person using it as their everyday chat.

### C1. Messages do not reach a closed phone unless the person turns a setting on (medium)

- **Exists.** Rung A4: Settings, Notifications, **Stay connected while HumanityOS is closed**
  starts a foreground service that keeps the connection open (`android/java/.../ChatService.java`,
  `src/notifications/stay_connected.rs`, the notices in `android/java/.../Notices.java`). The same
  notice rules as the desktop (`src/notifications/decide.rs`). The website has Web Push
  (`web/sw.js`, `src/relay/push_send.rs`); the server pushes only to a person with no socket
  open. Built 2026-11-20, "waiting on the phone" (now: the operator's phone received notices with
  it on, 2026-12-01).
- **Missing (2026-11-30).** It is OFF by default and the first run does not offer it (the setting
  lives only in `src/gui/pages/settings/notifications.rs`), so a new person gets nothing while the
  app is closed and will not know why (now built: (a); it is still off unless chosen). A tap on a
  notice opens the app, not the conversation (`Notices.openApp`) (now built: (b)). No wake lock.
  Nothing in the app or the docs deals with phone makers' battery savers, which can stop a
  background service even when Android would not; nothing asks for the battery exemption or says
  how to give it (now built: (c)). On iPhone, Web Push arrives only for a site added to the home
  screen (Apple's rule, notifications.md section 10), and nothing walks a person through adding it
  (now built: (d)).
- **Pieces.** (a) On a phone, the first run asks "Get messages while HumanityOS is closed?" with
  the cost in words (a notice stays in the bar, some battery), next to the existing step in
  `title.rs`; small. (b) A tap opens that conversation: an extra on the intent in `Notices.java`
  read at start in `src/android.rs`; small. (c) Settings, Notifications says when the phone's battery
  saver may stop the service (`PowerManager.isIgnoringBatteryOptimizations` in a Java class) and how
  to exempt HumanityOS; small. (d) A website card for iPhone: "Add to Home Screen to get notices",
  where notifications are turned on; small. (e) Measure on a cheap phone how long the service lives
  with the screen off. UnifiedPush stays the later battery-saving choice (platforms.md, A4).
- **Built 2026-11-30: (a) to (d)** (commit 5d2337a30; [notifications.md](notifications.md) section
  13). (a) On a phone, right after the server step, the first run asks "Get messages while
  HumanityOS is closed?" with its cost in words, Turn on or Not now, off unless chosen
  (`src/gui/pages/title_stay.rs`; question 6, settled by the orchestrator on this page's
  recommendation). (b) A tap on a message notice opens its conversation: the notice's intent goes
  to `android/java/.../Arrive.java`, and `src/links/mod.rs` opens it through the bell's own path,
  on saved servers only. (c) Under the
  switch, a plain line on phone makers' battery savers, whether Android already exempts the app
  (`ChatService.java`, `isIgnoringBatteryOptimizations`) and "Open the battery list"
  (`src/gui/pages/settings/notifications.rs`). (d) On the website in iOS Safari, a card with the two
  steps to Add to Home Screen (`web/chat/chat-notify.js`, `showIosHomeCard`). Since then: Android's
  notification permission is asked on Not now too (BUG-447, 2026-12-01), and staying connected
  comes back by itself after a phone restart or an update (`Boot.java`,
  `src/engine/connection_only.rs`; BUG-462, commit d7ebdfc43, 2026-12-04). **Still open:** (e) needs
  a phone (a cheap one); no wake lock was added; section 13's list of what only a phone proves (the
  tap opening its conversation, the battery list on each maker's phone, the iPhone card in Safari)
  waits for the operator's phone session; UnifiedPush stays later.

### C2. The app is heavy on prepaid data: install, updates and the website (medium overall)

- **Exists.** The release v0.1576.0 (read from GitHub 2026-11-30): `HumanityOS-android-arm64.apk`
  169,556,171 bytes; the smaller update's APK 43,307,692 bytes plus the files that changed
  (`src/updater/`, platforms.md "Smaller updates"). An install by itself waits for Wi-Fi; on mobile
  data the line offers the update with its size. (Now: until 2026-12-04 the smaller update ran only
  for a release whose signed manifest was already on it, and every other update downloaded the
  whole APK, BUG-460; at v0.1589.0 the APK is 189,146,475 bytes and the update APK 50,479,883.)
- **Missing (2026-11-30).** (a) **Pace.** 26 releases came between 2026-11-09 and 2026-11-29, and
  every release in platforms.md's measurement changed the program, so a phone that takes every
  update downloads about 26 x 44 MB, about 1.1 GB in three weeks. People without Wi-Fi at home
  either pay that or fall behind and see the offer daily. There is no slower choice for phones (now:
  Settings, Updates, How often has offered every hour down to once a week, or only at start, since
  2026-11-29, `data/updater/check_every.json`, but the app always looks when it starts, so it does
  not slow a phone opened every day, and nothing depends on mobile data). (b) **First install.** The
  two map packs are 82.6 MB of the 169.6 MB and never changed in nine releases; S8 (fetch them when
  the Maps page first needs them) is not built. S6 (a binary delta of the program) is not built. (c)
  **The website.** The chat page and its 104 files are about 2.6 MB, plus the 740 KB English word
  file `web/shared/i18n-en.js` that `shell.js` loads (computed from the files, 2026-11-30). Served
  uncompressed: a request with `Accept-Encoding: gzip` for `/chat/app.js` on united-humanity.us that
  day came back 197,290 bytes with no `Content-Encoding`, and the repo's nginx config
  (`scripts/nginx/humanity.conf`) turns no compression on. Compressed, the same files are about 1.0
  MB. (Now built: (c), below.)
- **Pieces.** (a) A slower update pace for phones on mobile data, for example "offer a program
  update at most once a week unless the release is marked as a security fix", in `src/updater.rs`
  and `src/updater/phone.rs` (the updater agent's lane this wave); small to medium, and the pace is
  the operator's call (question 2). (b) S8, optional map packs; small to medium. (c) Compression for
  scripts, styles and JSON in nginx (`gzip_types`, or files compressed ahead of time), safe and
  reversible server work; small. (d) S6, the program as a delta; large.
- **Built 2026-11-30: (c)** (commit 4e70fd270): done by hand on both live servers, and written into
  `scripts/provision-vps.sh` for a new server, with the reason in
  [SELF-HOSTING.md](../admin/SELF-HOSTING.md). `/etc/nginx/conf.d/humanity-gzip.conf` compresses
  scripts, styles, SVG, plain text, XML, wasm and the web manifest; JSON is left out on purpose,
  since API answers carry per-person data (the BREACH class). Checked 2026-12-08: `/chat/app.js`
  asked for with `Accept-Encoding: gzip` came back `Content-Encoding: gzip`, 65,504 bytes against
  204,561 plain. `scripts/nginx/humanity.conf` itself still turns nothing on; the conf.d file does.
  Also since: S3a, the update APK vouching for the changed files when a release has no signed
  manifest (BUG-460, commit c16eed41c, 2026-12-04; platforms.md "Smaller updates"), and a release
  published only once every file is on it. **Not built:** (a), held by the operator on 2026-11-30
  until real people install the app (question 2); (d) S6, "NOT BUILT" in platforms.md. The pace
  measured again: 13 releases from 2026-11-30 to 2026-12-08 (v0.1577.0 to v0.1589.0).
- **Built 2026-12-09: (b)**, S8 (platforms.md has the detail; `src/map_packs/`). The phone app's APK
  leaves out the two map packs: 82,654,934 of the v0.1589.0 APK's 189,146,475 bytes, so the next one
  is about 106.5 MB (106,491,541 bytes plus the small catalog), 44% less on the first install. The
  Maps page's Planet view offers them with their size and, on the phone, whether this is mobile data,
  and downloads only on Download (or, with Settings > Data's "Download them by themselves on Wi-Fi",
  by itself on Wi-Fi); progress, Stop, resume after a dropped connection, a failure line, and the
  other views working without them. Each pack is checked against `data/maps/packs.json`, a data file
  the APK's signature and every update's vouched data manifest carry, and again whenever the Planet
  view reads it. Settings > Data > Map packs fetches or removes them ahead of time. The first release
  after this change uploads the packs as release assets (the bundle-data job); until then the raw
  file host at the tag serves them.

### C3. Calls do not work in the phone app (medium)

- **Exists.** One-to-one calls with camera on the website (`web/chat/chat-voice-calls.js`,
  `chat-voice-webrtc.js`) and voice rooms in both apps; live voice on the desktop
  (`src/net/voice.rs`, cpal and Opus); calls carried through the server's own forwarder on UDP
  3478, opened on both live servers ([call-forwarder.md](../admin/call-forwarder.md)).
- **Missing (2026-11-30).** `android/AndroidManifest.xml` asks for no `RECORD_AUDIO` (and no
  `CAMERA`), and nothing in the repo asks for either, so the phone app cannot capture the
  microphone: a call or a voice room joined from the app cannot carry the person's voice (now built:
  (b); still no `CAMERA`). The phone's list of what it lacks
  (`crates/humanity-core/src/platform/device.rs`) names only the 3D world and launching programs,
  so the screen does not say so (now built: (a)). Calls use UDP only; a network that blocks UDP
  cannot call (now built: calls over TLS on port 443, the status below).
- **Pieces.** (a) Until calls work, add the microphone to `device.rs`'s list so the call buttons say
  plainly what is missing and point at the website; small. (b) The permission in the manifest, the
  runtime request through a small Java class (as `Notices.java` asks for notices), and cpal's
  AAudio capture proven on a phone; medium. (c) The camera for video calls; medium, after (b).
- **Built 2026-11-30: (a) and (b)** (commit 3cea50ec3; [platforms.md](platforms.md), "Calls in the
  phone app"). (a) `Capability::VoiceCalls` in `crates/humanity-core/src/platform/device.rs`, and
  every way into a call (Call on a card, Accept, a voice room's join) goes through
  `src/gui/pages/chat/call_gate.rs`, which says why when the device cannot. (b) `RECORD_AUDIO` in
  the manifest, asked only when a call starts or is answered (`android/java/.../Microphone.java`,
  `src/gui/pages/chat/mic_access.rs`), with "Open Android's settings" and the website chat when it
  is refused for good; the capture is the desktop's own `src/net/voice.rs` on AAudio. Calls carried
  sound both ways between the phone app and the website on the operator's phone on 2026-12-02 (the
  journal), with fixes from his tests around it: Call in a phone conversation's menu (BUG-448), a
  call that connects on a phone nobody is touching (BUG-455) and ends when the other person is not
  online (BUG-456), mute that sends nothing (BUG-457), a playback jitter buffer, the voice-call
  preset so the phone's echo cancelling applies (commit 26e446f39), later calls working like the
  first (BUG-458) and lost-packet repair (commit 9d4f36062). **(c), the camera: its first half built
  2026-12-08** for scanning codes (C6 (b), C11 (c)): `CAMERA` in the manifest with the camera marked
  optional, asked for only when Scan is tapped after the scanner says why, with Ask again, "Open
  Android's settings" and the pasted link when refused (`android/java/.../Camera.java` on Camera2,
  `src/gui/scan/`; [the comparison](../reference/research/2026-12-08-qr-scanning/README.md)).
  **Still open:** video in calls, which needs from that layer a front camera, steady colour frames
  and an encoder (the comparison, section 1); and the phone session that proves the
  echo-cancelling source and whether the chirp is gone (PRIORITIES TIER 0 item 1), which needs a
  phone.
- **Status (2026-12-08): calls over TLS on port 443 built in the relay and both apps, not yet live.**
  The relay's forwarder also takes TURN over TCP (`src/relay/call_stream.rs`), reached as TURN over
  TLS on port 443 through nginx's front door (`scripts/nginx/humanity-stream.conf`: the TLS hello's
  name decides, so the website keeps port 443 too), and offers `turns:<name>:443` when the server has
  a TURN name. The desktop and phone app try UDP first and open the TLS route after three seconds of
  silence (`src/net/turn_stream.rs`, rustls); browsers use their own TURN client. Over that route both
  apps say once that the call goes through the server over a web connection, and the call bar keeps
  the line (`calls.route_tls_line`); when credentials came but no route reached the forwarder, the
  line now names the network or the relay (`calls.unreachable_line`) instead of blaming the server's
  setup. Why this shape, the alternatives, the cost (about 30% more bandwidth than UDP, an estimated
  0.1% of a core per caller) and the sources: [the research note](../reference/research/2026-12-08-calls-over-443/README.md).
  **Left, the operator's:** DNS names (`turn.united-humanity.us`, `turn.public.guide`) and applying
  the server config ([call-forwarder.md](../admin/call-forwarder.md), "Calls over TLS on port 443");
  then a call from a phone on a network that blocks UDP.

### C4. No voice messages in either app (medium to large)

- **Status (2026-12-08): rung 1 built in both apps** ([voice-messages.md](voice-messages.md)):
  hold, slide or tap to record in a direct message or a group, Ogg Opus at 12 or 16 kbit/s sealed as
  a private file, the player row, the `voice_message` reach row enforced by the relay and the
  recipient's app, the phone's microphone card. What only a phone proves (Android's question, the
  echo-cancelling source, the feel of hold and slide) is listed in that doc's section 5, for the
  operator's adb session. Commit 5289b8ac3, on main after v0.1589.0:
  `src/gui/pages/chat/voice_note.rs`, `web/chat/chat-voice-notes.js`, the levels and limits in
  `data/chat/voice_messages.json`, the reach row in `src/relay/handlers/reach.rs` and
  `src/engine/reach.rs`. **Still open:** that section 5
  (needs a phone, and Firefox and Safari were not run) and the later rungs in voice-messages.md
  section 1 (lock while holding, a pause, listening before sending, playback speed, a "played"
  mark).
- **Exists (before 2026-12-08).** The reach rules already reserve the kind: "`voice_message` (no voice messages exist
  yet)" ([blocking-and-safe-mode.md](blocking-and-safe-mode.md), the kinds the relay enforces).
  Sealed file attachments in direct messages and groups (`src/gui/pages/chat/attach_send.rs`,
  `attach_view.rs`), Opus in the desktop (`unsafe-libopus`).
- **Missing (before 2026-12-08; now built, rung 1 above).** Recording (hold to record, release to
  send), encoding small (Opus at a speech bitrate of 8 to 16 kbit/s is 60 to 120 KB a minute),
  sending as a sealed attachment, and a player row with a play button and its length, in both apps.
  On the phone it needs C3's microphone first.
- **Pieces.** The record-and-send row in the composer (`src/gui/pages/chat/composer.rs` and the
  phone composer), the attachment kind, the player row, the website twin
  (`MediaRecorder` in `web/chat/`), and the reach kind wired; medium to large.

### C5. Typing on the phone uses basic key events (check small, fix medium to large)

- **Exists.** The keyboard comes up, and the box being typed in stays above it
  (`src/gui/visible_area.rs`, `android/java/.../VisibleArea.java`, BUG-407).
- **Missing (2026-11-30).** platforms.md, A1, still to do: "the on-screen keyboard is
  NativeActivity's (basic key events: GameActivity's full text input needs Java code and Gradle, a
  later step)" (now built: (b), without GameActivity or Gradle). A chat app lives on its keyboard.
  Whether word suggestions, swipe typing, voice typing, the keyboard's emoji and letters like ñ
  arrive through basic key events is not written down anywhere; only a phone shows it (now: the
  operator's phone answered part on 2026-12-01: swipe typing typed nothing, and the keyboard said
  emoji pictures were not supported). Pasting a picture from the clipboard does not work on a phone
  (android/README.md).
- **Pieces.** (a) Check each of those on a phone and record it in android/README.md; small. (b) If
  they fail: full text input through GameActivity (winit's `android-game-activity`) or a Java input
  connection of our own; medium to large, and it touches the "no Gradle" build (`android/build-apk.sh`).
- **Built 2026-12-04: (b)**, after the operator's check of 2026-12-01 found swipe typing and the
  keyboard's emoji typing nothing (BUG-461, commit 03a5dec4b, in v0.1588.0; platforms.md "The
  keyboard"). Not GameActivity (it extends AppCompat, whose 17 libraries would be merged by hand
  without Gradle, and winit drops its text events): the app's own text connection,
  `android/java/.../TextInput.java` (Android's `BaseInputConnection` over a copy of the box) with
  `src/gui/text_input.rs`, so composed
  words, picked suggestions, swipe typing, voice typing and the keyboard's emoji arrive as text;
  secret boxes ask for a password keyboard with no suggestions and no learning. Emoji in a text box
  draw as the emoji pack's pictures since 2026-12-05 (commit 810624e8b). **Still open, needs a
  phone:** (a) again on v0.1588.0 or later (swipe typing, suggestions, voice typing, the keyboard's
  emoji, letters like ñ, on each keyboard the village uses), written into android/README.md
  (BUG-461's "Not proven"). Pasting a picture from the clipboard still does not work on a phone.

### C6. Finding and adding people in the village (medium)

- **Exists.** On the desktop, the people column lists Friends and the server's Members
  (`src/gui/pages/chat/right_panel.rs`). The People page (its member directory and Look someone up, 2026-12-19) is in the
  phone's menu. A stranger's message is refused with "send a contact request" (5 a day), which the
  other person accepts or ignores. Groups invite by a 7-day ticket (`p2p_groups.rs`
  `mint_and_copy_p2p_invite`). The only QR code is for moving your own identity to another device
  (`src/gui/pages/settings.rs`).
- **Missing (2026-11-30).** On a phone the chat's people column is not shown at all ("The people
  column is not shown on a phone yet", `src/gui/pages/chat/phone.rs`), so the chat offers no way to
  see who is on the village server (now built: (a)). No "add me" code or link on a profile (now
  built: (b)); the phone app has no camera to scan one. A group invitation is a ticket to copy, send
  and paste, which a person new to apps will not follow (now built: (c)). The planned People page
  (`data/gui/navigation.json`, item `people`) is not built.
- **Pieces.** (a) A People button in the phone's chat header (`src/gui/pages/chat/phone_header.rs`)
  that opens the existing people column as a full-screen list; small to medium. (b) "Show my code" on
  the profile: a QR and a link that open that person's card with Follow and Message (the QR painter
  exists in `settings.rs`); medium with scanning (needs C3's camera permission), small as a link.
  (c) Invite to a group from the person's card, sent as the sealed message it already is, with Join
  as a button in the receiver's conversation; small to medium.
- **Built 2026-11-30: (a) to (c), both apps** (commit 9e7e5bc61; [chat-layout.md](chat-layout.md),
  "Finding and adding people"). (a) A People button in the phone's chat header opens a full-screen
  list: the open conversation's people, then friends, then the server's list, searchable by name or
  by the start of a key (`src/gui/pages/chat/people.rs`, `web/chat/chat-people.js`). (b) My code: a
  QR and the link `https://<server>/add#<code>` (`src/gui/pages/chat/people/my_code.rs`,
  `add_link.rs`; the QR painter moved to `src/gui/widgets/qr.rs`; the website's
  `web/pages/add.html`); a phone's own camera app opens the link, the /add page offers the app, and
  Add on the card sends the existing contact request only when tapped ("who can reach me" stays
  Friends: question 9, settled by the orchestrator on this page's recommendation). (c) Invite from a
  friend's card: the group's ticket sent in a sealed direct message, drawn as the group's name and a
  Join button, never the ticket (`src/gui/pages/chat/people/group_invite.rs`). The operator used
  People and My code on his phone (BUG-449, 2026-12-01: Back now closes them). **Scanning built
  2026-12-08:** Scan beside My code (People on a phone, the desktop's people column, the website's
  People list and Account menu) reads someone's My code with the camera, and the link it holds goes
  to the app's link router exactly as the link opened from outside does (`links::arrive`; the
  website: the paste path, `pastedCode` then `openCode`); a code that is not ours keeps the camera
  reading and says why, and someone's device-link code is never opened (`src/gui/scan/`, quircs as
  the decoder, `web/chat/chat-people.js` `scanCode`). A desktop says scanning is on the phone and
  takes the link pasted; a browser without a code reader says so. Not yet run on a phone (the
  checklist is in android/README.md). **Still open:** the People page in the menu
  (`data/gui/navigation.json`, item `people`, still `"page": null`).

### C7. Photos cost the sender and every friend full size (small to medium)

- **Exists.** Upload limits per server; metadata stripping; non-friends' pictures wait for a tap
  (`attach_view.rs`).
- **Missing (2026-11-30).** No step shrinks a picture before it is sent (nothing in `attach_step.rs`,
  `attach_send.rs` or the website's `chat-file-transfer.js` resizes), so a phone camera's photo goes
  at its full size, and each friend downloads it (now built: (a)). A friend's picture loads by
  itself on any network; no setting says "pictures on Wi-Fi only" (now built: (b)).
- **Pieces.** (a) Send pictures at a phone-sized resolution by default, with "send the original" as
  a choice, in both apps; small to medium. (b) "Load pictures by themselves: always, on Wi-Fi only,
  never" in Settings, using the metered check the updater already has (`UpdateInstall.metered`);
  small.
- **Built 2026-11-30: (a) and (b), both apps** (commit b81e0e848;
  [chat-data-saving.md](chat-data-saving.md) sections 1 and 2). (a) A picture goes at most 1600 px
  on its longest side at JPEG quality 80, the camera's orientation applied and none of its hidden
  data kept; the step shows the size it will send and offers "Send the original"
  (`src/gui/pages/chat/attach_shrink.rs`, `web/chat/chat-data-saving.js`). (b) Settings, Privacy,
  Files in messages, "Pictures on mobile data": Load them, or Tap to load (the default), from
  Android's metered check (`src/gui/pages/chat/attach_mobile_data.rs`) and on the website from
  Save-Data or a cellular connection: two choices, not the three this piece named. **Still open**
  (chat-data-saving.md, "Not covered yet"): a public video's poster and a Media card still load by
  themselves; Safari and Firefox do not say when they are on mobile data, so the website loads
  pictures there; market pictures are not shrunk (section 3 below).

### C8. A direct message typed while the connection drops is refused, and none shows it was sent (small, then medium)

- **Exists.** A room line shows "Sending...", then posted, or "Not sent" with why, and "Not
  confirmed by the server yet" after 20 s. The server already answers a direct message put that
  carries a `ref` with `dm_put_ok` once it is in the mailbox (`src/relay/handlers/dm_answer.rs`), but
  only friendship passes use it (`src/engine/put_answer.rs`) (now: every direct message put carries
  one, (a)).
- **Missing (2026-11-30).** With no connection the app refuses the send: "Not connected; DM not
  sent." (`src/gui/pages/chat.rs`, the send path) and keeps the words in the box; no outbox sends
  them when the connection returns (now built: (b)). A direct message row shows no "sent" mark (now
  built: (a)). No delivered or read marks ("neither exists globally yet",
  [per-person-controls.md](per-person-controls.md)).
- **Pieces.** (a) Carry a `ref` on every direct message put and show a sent mark when `dm_put_ok`
  comes back, "not sent, tap to retry" on a refusal or 30 s of silence; small. (b) An outbox: words
  sent while offline wait in the device's sealed store, marked "waiting to send", and go when the
  connection returns, in both apps; medium. (c) Delivered and read marks are a privacy choice
  (question 7); medium.
- **Built 2026-11-30: (a) and (b), both apps** (commits b81e0e848 and 0053e8a37;
  [chat-data-saving.md](chat-data-saving.md) sections 3 and 4). (a) Every direct message put carries
  a `ref`, and a quiet check mark shows once the relay answers `dm_put_ok` (a room line's once its
  copy comes back); a refusal shows "Not sent", why, and "Edit and send again"
  (`src/gui/pages/chat/outbox.rs`, `web/chat/chat-outbox.js`). (b) A message written offline reads
  "Waiting to send" and goes when the connection returns, in order, once each, at the relay's pace;
  a direct message is sealed at Send and waits inside the encrypted DM store
  (`src/net/dm_store.rs`), a room line in memory only (fixing BUG-439). Since then: a full mailbox
  is paged by bytes (BUG-465) and a direct message is no longer lost when a connection falls behind
  the relay (BUG-466), both 2026-12-08. **Still open:** (c), a privacy choice (question 7: the
  orchestrator took this page's recommendation on 2026-11-30, a sent mark now and no read marks; it
  was not put to the operator); the outbox's open items in chat-data-saving.md (a repeat after a
  lost answer, no size cap, no "Edit and send again" for a direct message on the website).

### C9. No cheap phone has run the app, and one failure would show no words (medium)

- **Exists.** The build targets Android 8.0 and later, arm64 only (`android/build-apk.sh`:
  `MIN_SDK=26`, `ABI=arm64-v8a`); the pages-only start; drawing only on change.
- **Missing (2026-11-30).** On Android the GPU is asked for through Vulkan only
  (`src/renderer/mod.rs`, the backends) with wgpu's standard limits (`src/renderer/pages_gpu.rs`),
  and a phone whose driver offers no fitting adapter stops at
  `.expect("No suitable GPU adapter found")` with nothing on the screen, against the rule that a
  person is told what their hardware cannot run (now built: (b)). Memory use on a 2 to 3 GB phone is
  not measured. Storage after the first start is roughly 450 MB by platforms.md's sizes (the APK
  Android keeps, 169.6 MB; the program unpacked, 124.6 MB, since the manifest sets
  `extractNativeLibs="true"`; the page files, 160.1 MB) (now: the APK is 189.1 MB at v0.1589.0,
  and the manifest still sets `extractNativeLibs="true"`). A phone whose Android is 32-bit cannot
  install an arm64-only APK.
- **Pieces.** (a) Run the APK on a cheap phone (whatever the village has) and record start time,
  memory and storage; small, but it needs the phone. (b) A GL fallback for the pages, and words on
  screen when no adapter fits; medium. (c) A lighter phone program (leaving out game code a phone
  never runs); large, later.
- **Built 2026-11-30: (b)** (commit 3cea50ec3; [platforms.md](platforms.md), Android).
  `src/renderer/gpu_choice.rs` ranks every adapter offered, and the first whose device starts draws
  the pages, on wgpu's light (WebGL2) limits if it falls short of the standard ones; Android and
  Linux try OpenGL ES 3.0 only after Vulkan found nothing. When nothing can draw, Android's own
  dialog (`src/engine/no_gpu.rs`, `android/java/.../NoGpu.java`) says what the app needs, what this
  phone offered and why each fell short, and opens the website chat at the chosen server. **Still
  open:** (a) needs a phone (whatever the village has: start time, memory, storage); the OpenGL path
  and the dialog have not run on a weak phone (none here); (c), large, later.

### C10. Joining the village server, and the first minutes (small to medium)

- **Exists.** The walk-through for "Install unknown apps" and Play Protect's warning
  ([android/README.md](../../android/README.md)); the website's Download page offers the APK when a
  release carries it; the first-run steps held at zero phone faults ([phone-tester-path.md](phone-tester-path.md)).
- **Missing (2026-11-30).** The phone app opens no links: the manifest's only intent filter is the
  launcher, so a link to the village server opens the browser, and the server step needs its address
  typed by hand (an empty box means united-humanity.us) (now built: (a)). No language choice in the
  first run (it matters once a translation exists) (now built: (b)). Google's developer verification goes global in
  2027: after that an app from
  an unregistered developer installs only through a one-time "advanced flow" with a 24-hour wait, or
  ADB; a free Limited Distribution account covers up to 50 authorized devices
  ([the distribution finding](../reference/findings/2026-11-14-app-distribution-costs.md), section
  4.2; rung A3 in platforms.md). A village of a few hundred phones is past 50 (question 5).
- **Pieces.** (a) A join link (`https://<server>/join`) that the app opens through an App Links
  intent filter and that pre-fills the server step, with the same page on the website for iPhones;
  small to medium. (b) The language choice as the first-run's first line; small.
- **Built 2026-11-30: (a)** (commit 5d2337a30; [notifications.md](notifications.md) section 13,
  items 5 and 6). `https://<server>/join` (`web/pages/join.html`) offers the app on Android, the
  download, or the website chat, with a line for iPhones; the app's button hands over
  `humanityos://join?...`, which a router driven by `data/links/kinds.json` checks
  (`src/links/mod.rs`, `src/links/join.rs`). The app asks "Join <name>?" and connects only on yes;
  during the first run the yes chooses the server, which the chat then connects to once the person
  has joined (since 2027-01-01; it filled the server step before). It is a custom scheme opened from that page,
  not a verified App Link, on purpose: an APK cannot name a village server's address before the
  server exists (section 13 gives the reasons; App Links stay the upgrade).
- **Built 2026-12-08: (b).** (Checked against the code 2027-01-01: the website's welcome step,
  `web/pages/start-app.js`, now takes the browser's language itself, since its guide opens from
  Help only; and the app's first run is one window, `src/gui/pages/title_begin.rs`: the languages at
  its top, then the name and Join. What follows is how it was built.) The first run opens on a language step in both apps, before the
  storage chooser and the welcome: every language file by its own name ("Español", "日本語"), from
  the files themselves (`humanity_core::i18n::languages`; on the website `i18n.languages()`, which
  `scripts/gen-i18n.js` writes from `data/i18n/*.json`), and one line saying a word not translated
  yet shows in English. It is preselected from the device's language when there is a file for it:
  Windows' display languages, the phone's `Locale.getDefault()` through JNI, a Linux locale, or the
  browser's `navigator.languages`, matched by one rule in both apps (RFC 4647 Lookup, then any file
  of the same language), held to one list of cases by both apps' tests
  (`scripts/tests/fixtures/language-match.json`). A tap uses the language at once; Continue keeps
  it (the settings on the desktop, `humanity_language` on the website). A join link (piece (a))
  that opens the app for the first time leaves the language step first and puts its address in
  the server step that follows the welcome (`src/links/join.rs`). Every control is a
  finger's size and the step needs no keyboard (`src/gui/phone_path_tests.rs` holds
  `first_run_language` at no fault). Desktop: `src/gui/pages/title_language.rs`; website: the
  first step of `web/chat/chat-onboarding.js`; Settings' language list on the website now comes
  from the same files instead of a list in the markup. Tests: `title_language_tests.rs`,
  `scripts/tests/first-run-language-web.test.js`; snapshots `first_run_language` and
  `first_run_language_phone`. **Still open:** whether Chrome's intent link opens the app needs a
  phone; question 5; the web guide's own steps carry English written in the code (only the words
  that come by key follow the chosen language); the Android language read is not compiled locally
  (no Android target on the build machine), so CI's Android build is its first compile.

### C11. A lost, broken or second phone (small for words, medium for scanning)

- **Exists.** Restore from the 24 words; recovery through trusted people (a good fit for a village:
  neighbours hold the pieces); the website can scan a device-link QR with the camera on Android
  Chrome (`web/chat/chat-profile.js` `scanQrWithCamera`), not on iPhone Safari.
- **Missing (2026-11-30).** The phone app cannot scan (no camera), so a second phone means typing 24
  words. The server keeps direct messages for 30 days by default (`dm_mailbox_ttl_days`,
  `src/relay/storage/dms.rs`); older history lives only on the lost phone, and after forward secrecy
  it comes back only by transfer from another device or the encrypted backup
  ([dm-forward-secrecy.md](dm-forward-secrecy.md)). Uninstalling the app deletes the identity
  (android/README.md). On the website, the answer to the request for lasting storage goes only to
  the console (`web/chat/crypto.js` `requestPersistentStorage`), so a person whose browser may clear
  it is not told (now built: (b)).
- **Pieces.** (a) The words, on the recovery phrase step and in F3: what a lost phone keeps and
  loses; small. (b) Say on the website when lasting storage was refused; small. (c) Scanning in the
  app, after C3's camera; medium.
- **Built 2026-12-08: (a) and (b).** (a) The first run's recovery phrase step in both apps
  (`src/gui/pages/title.rs` `draw_step_identity`, `web/chat/chat-onboarding.js` step 1) says
  the 24 words bring back the account and the direct messages the server still holds (30 days
  unless it sets another), that older ones lived only on the device, and that deleting the app's
  data (an uninstall on a phone, clearing the browser's data on the website) deletes the key. The
  same words went into the Library's "Unfinished software"
  (`docs/user/rights/unfinished_software.md`, the list of what can go wrong) and "How your privacy
  is built" (the things it cannot control), and on 2026-12-08 into F3's short page
  (`docs/user/what_is_protected.md`). A test holds that the days the words name are the relay's own default. (b) When
  `navigator.storage.persist()` says no, or the browser cannot be asked, a card above the chat's
  messages says what that means and what to do; "Got it" is remembered in that browser
  (`web/chat/chat-storage-card.js`, `scripts/tests/storage-card-web.test.js`).
  Commit 21864267f, on main after v0.1589.0. **Built 2026-12-08: (c).** The first run's identity
  step has "Scan the code from my other device": the device-link code of Settings, Account, Link a
  Device, scanned (or pasted on a desktop), becomes this device's account through the path the
  typed 24 words take (`title::recover_from_seed`, `net::identity::device_link_seed`, which reads
  the link and the website's copied JSON alike); a My code scanned there says what it is. Not yet
  run on a phone. Nothing of C11 is still open.

### C12. Searching inside direct messages and groups (medium)

Room search goes to the server (`GET /api/search`).
Direct messages and groups are sealed, so the server cannot search them, and no search over the
device's own store exists (2026-11-30; now built, below). A search over the local DM store
(`src/net/dm_store.rs`) and the group logs, in both apps; medium.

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
phone keyboard, and the time on a cheap phone's processor. Commit 21864267f, on main after
v0.1589.0.

## 2. Organising and voting (second)

### O1. A village vote is not one person, one vote (large)

- **Exists.** Signed proposals and votes in both apps (`src/gui/pages/votes.rs`,
  `web/pages/votes.html`, `src/relay/api_v2_governance.rs`), nine proposal types as data
  (`data/governance/proposal_types.ron`), quorum and pass threshold per type, scheduled re-votes
  ([scheduled-revotes.md](scheduled-revotes.md)). Governance has no phone layout faults.
- **Missing.** "Vote weight is the voter's trust score at vote time, capped at 0.95"
  (`src/relay/storage/governance.rs`). The score is built from credentials, vouches, activity,
  account age, market activity and reputation (`data/identity/trust_weights.ron`, where economic
  stake is to include a Solana stake in a later phase), so a new villager's vote counts for little.
  The electorate is every member of the server (`member_total`), and anyone can make another key
  with no sign-up, so the server alone cannot say who is a villager.
- **Pieces.** Organisation decisions, rung 6 of [organisations.md](organisations.md), planned in its
  section 8d: proposals and votes as acts of the organisation's own signed log (never a server's
  `proposal_v1`), its roster as the electorate, one vote each, counted by every member's app and made
  final by the minute book; large. Question 8.
- **Not built; being designed (2026-12-08).** The operator answered question 8 on 2026-11-30: one
  member, one vote in a village organisation, with no money in it ("That's good for now."). On
  2026-12-07 he added that each organisation chooses at setup between a minutes book (a recorded
  close is final) and none (nobody needs to be online; late votes can count); on 2026-12-09 a book
  became the default, and on 2026-12-10 groups without a book were dropped from the first build
  ("Yeah, let's do that."), so every organisation keeps a minute book. Since 2026-12-05 the decisions rung has been built on a branch and refused by two critics
  more than once, then redesigned; on 2026-12-08 its round-eight design was still under review on
  paper, with more questions for the operator once it survives (a first-build size, the words for
  the organisation door that lets members reach you, a book by default) (the journal). The door itself
  (rung 0, its own separable part of that design) was built on 2026-12-09 in both apps: members'
  change notes reach you through passes whatever your message setting (`src/relay/handlers/door.rs`,
  `src/gui/org_door.rs`, `web/shared/org-door.js`). Nothing on
  main counts a vote per organisation yet (`crates/humanity-protocol/src/org.rs` has no `propose` or
  `vote` act; checked 2026-12-14), and server-wide votes still weigh by trust. The build plan, written
  2026-12-14, is organisations.md section 8d (rungs 6a to 6e first).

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
  (`tests/fixtures/phone-path-budget.txt`) (now 73, below).
- **Pieces.** Rung 3 first (calendar, announcements, members' chat); medium to large. The Calendar
  page's phone faults; small to medium.
- **Not built (2026-12-08).** Rungs 3 to 5 are as above ([organisations.md](organisations.md),
  section 7), and `src/gui/pages/calendar.rs` is still private only. The Calendar page's phone
  faults are 73 today (they rose from 63 with the new phone menu of 2026-11-30), still the most of
  any page (`tests/fixtures/phone-path-budget.txt`).

## 3. The market (third)

- **Exists.** Listings with up to five pictures, search, reviews, seller profiles, sealed
  "Message seller", trades both people confirm (`src/gui/pages/market.rs`, `web/pages/market-app.js`,
  `src/relay/storage/marketplace.rs`). Price, payment methods and place are free text, which suits
  "50 pesos a kilo, cash or by phone". The website's Market has no phone fault; the app's has 6.
- **Missing.** The app's 6 phone faults; listing pictures shrunk before upload and loaded on Wi-Fi
  only (the same work as C7); a "near me" or "in this village" filter is the place field searched as
  text. Small to medium.
- **Not built (2026-12-08).** The app's Market still has 6 phone faults
  (`tests/fixtures/phone-path-budget.txt`); chat's phone-size pictures (C7) do not reach listing
  pictures (no shrink step in `src/gui/pages/market_publish.rs` or `web/pages/market-app.js`); no
  "near me" filter.

## 4. Money (last, briefly)

The market records a sale and moves no money, and the Solana wallet was removed on 2027-01-01 (wallet.md).
Anything that moves money carries laws and platform rules (platforms.md), so it starts with a dated finding
([findings README](../reference/findings/README.md)), after chat, organising and the market.
Nothing started by 2026-12-08.

## 5. Under everything

### F1. Language (medium for the tooling; the translation is volunteer work)

- **Exists.** Every word by key: `data/i18n/en.json` holds 9,448 strings, about 88,000 words (now:
  10,066 strings and about 96,000 words, 2026-12-08). A language falls back to English key by key;
  a new `data/i18n/<code>.json` loads with no code change
  (`crates/humanity-core/src/i18n.rs`, `web/shared/i18n.js`); Settings has a Language choice in both
  apps ([ui-system.md](ui-system.md), "Words"). `es`, `fr`, `ja` and `zh` are 37-string starts.
- **Missing (2026-11-30).** 2,324 strings in the app and 3,793 on the website are still written in
  code (`tests/i18n_literal_budget.txt`, `scripts/tests/fixtures/i18n-web-budget.txt`); the largest
  on the chat path are `src/gui/pages/settings.rs` (241), `chat/modals.rs` (71, the search and pins
  dialogs) and `settings/recovery.rs` (62) (now: 2,305 and 3,755; `settings.rs` 241, `modals.rs` 63
  since the search moved to its own dialog, `recovery.rs` 62). The glossary (`data/glossary.json`)
  and the Library are English only. The everyday pages alone are roughly 2,300 strings and 19,000
  words (counted by namespace from en.json, 2026-11-30). There is no help for a translator: no list
  of untranslated keys by page, no context or screenshot for a key, no way to suggest a translation
  from inside the app, no review step. Plurals are one and other only (`tn`).
- **Pieces.** Bring the chat path's remaining words to keys; a translator's view (a page that lists
  a language's missing keys for the everyday pages with the English beside them and where each
  shows, writing a `<code>.json` to share); then a volunteer; medium.
- **Not built (2026-12-08).** No translator's view (no such page in `src/gui/pages/` or
  `web/pages/`) and no volunteer (question 10); `es`, `fr`, `ja` and `zh` are still 37-string starts.
  Ready for one: since 2026-12-08 the native app draws 159 scripts from bundled Noto fonts, with
  right-to-left text (commit cde461e26), and since 2026-12-13 Chinese, Japanese and Korean from
  its own Noto Sans CJK, so a translation's letters draw in the app on any phone.

### F2. A server for the village (small, mostly operations)

- **What it takes.** The measured needs (SELF-HOSTING.md, 2026-11-28, with a handful of people):
  1 core at about 1%, the relay about 80 MB of memory, 512 MB at least and 1 GB comfortable, 16 to
  20 GB of disk; the program is 46,464,608 bytes (`HumanityOS-relay-linux-x64`, v0.1576.0).
  `scripts/provision-vps.sh` builds it from bare Debian with the domain and a mail address in
  `node.env`; the call port needs `HUMANITY_OPEN_CALL_PORT=1`; the owner claims the server with a
  code from its log, once. A Raspberry Pi 4 or 5 also works (SELF-HOSTING.md).
- **Measured since 2026-12-23** by the load test (`just load-test`, `scripts/load-test.js`; on GitHub's
  4-core machines): 25 to 600 people arriving, chatting and walking, with memory, database growth and
  bandwidth. The figures are in [flood-defense.md](flood-defense.md) section 14. Still not measured:
  calls, which weigh most (every call's sound passes through the forwarder), and pictures.
- **Joining the other servers.** Links are trust tier 2, set by both operators; shared rooms only,
  direct messages are not federated ([federation-activation.md](federation-activation.md)). A server
  run by someone other than the operator is a third-party peer, Phase 4, not opened yet, and its
  bans would count in shared rooms (the "Before Phase 4" decision). Question 3.
- **Backups.** Continuous backup is set up in Server Settings, ADMIN, Backups, to a disk, a bucket
  or another trusted server; a restore is a shell step on purpose; carry `backup.key` and
  `erased-accounts.key` with the database.
- **From a phone.** Moderation, channels, invites, federation trust, backups and the Admin map are
  in Server Settings on the phone app (5 layout faults left; now 7, counted again with the new
  phone menu of 2026-11-30) and the website's Server settings page. Setting the server up and restoring it
  need a shell once.
- **Status 2026-12-08** (the load test was built 2026-12-23). Not built: servers run by
  other people (Phase 4) and direct messages between servers, both queued in the journal on
  2026-12-01, not started. Built since: each server says who runs it, from the 2026-11-30 legal
  findings (an owner's notice in Server Settings, Overview, and at the top of the website's /privacy:
  who is responsible, one contact, the country, the regulators people may complain to; commit
  a917b8b7d), and every connection the desktop, the phone app and the relay make offers
  post-quantum TLS first, which both live servers agree (commit b7034bc2d, 2026-12-06). Question
  3 is partly answered (below); neither a Philippine nor a Singapore server is set up or paid for
  (operator, 2026-12-01).

### F3. Telling people plainly what is protected (small)

What the apps protect: direct messages and groups are sealed, and the server's mailbox stores no
sender (each direct message is two sealed copies, the recipient's and the sender's own, 30 days by
default, read or not; group messages have no end date); no email, phone number or password is held
anywhere; a
notice on a locked phone (with a PIN, pattern or password) shows nothing (now: since 2026-12-01 it
shows by default a line naming nobody, "Something new arrived", and the whole notice if the phone
is set to show sensitive content when locked; turned off, nothing); a stranger cannot message you
until you accept; location data is stripped from most photos before they leave (not yet from every
kind: the page below lists the gaps).

What a person must be told, in the first run and a short Library page (the long version is
[how your privacy is built](../outreach/how_your_privacy_is_built.md)):

- **Rooms are not sealed.** The server and its admins can read every room line; a room open to
  Anyone is readable on the web and may be shared with linked servers.
- **The server knows who you are and whose mailbox you write to:** its log writes the first part
  of your key and your name at every sign-in (no time limit on united-humanity.us), the mailbox
  stores whom each sealed message is for, and an address goes into the logs (the web server's,
  about three days; the rate-limit guard's, about five weeks; the relay's, when it refuses a sign-in
  for rate). Only the sender of a sealed direct message is never written down. So who runs the
  village server matters as much as the code.
- **The recovery phrase is the account.** Lose the phone and the paper and the account is gone,
  unless trusted people hold pieces. A lost phone loses direct messages older than the server's
  30 days. Whoever later gets the 24 words opens every sealed message a server or a backup still
  holds (no forward secrecy yet).
- **A shared phone is a shared account** unless the key is locked with a passphrase or PIN; a phone
  locked only by a swipe shows every notice whole.
- **Who sent a bug report** is seen by the server's admins and moderators.

**Status 2026-12-08: built.** The short page is "What is protected, and what is not"
([docs/user/what_is_protected.md](../user/what_is_protected.md)), first on the Library's Your
Privacy shelf (slug `what-is-protected`). It says every point above in plain words and names no
algorithm. The first version promised more than the code does; an independent check the same day
found it, and the page now says the uncomfortable parts: the mailbox stores whom each message is
for and keeps two copies, read or not (`src/relay/storage/dms.rs`), and backups keep them up to
about 15 days longer, plus the newest ten made by hand; the relay's log writes key and name at
every sign-in and an address when it refuses one for rate (`src/relay/relay.rs`,
`src/relay/handlers/sign_ups.rs`); the logs' times on united-humanity.us (web server about three
days, the rate-limit guard about five weeks, the relay's log no limit); room messages kept forever
by default (one year since 2026-12-24, BUG-469, or the time an admin gives the server or one room:
`docs/design/chat-channels.md` section 9; pinned ones and #announcements kept); groups' names, members,
times and sealed messages copied to linked servers and kept until an erasure (`src/relay/api_v2_objects.rs`,
`src/relay/storage/account.rs`); the photo gaps (an MP4's recording time, WebM and MKV, TIFF, DNG,
BMP and raw, the website's HEIC and AVIF to public places, the switch remembered off:
`crates/humanity-protocol/src/strip_video_metadata.rs`, `src/net/file_clean.rs`,
`web/shared/upload-clean.js`); no forward secrecy yet (docs/reference/cryptography.md); a server
whose owner said nothing says so (`web/shared/server-operator.js`); and the push company, used only
while the site is closed, learns which server sent a notice (`src/relay/push_send.rs`). Still true as
first written: the sealed messages, no sign-up, the locked-screen line and the notice's default
(`notifications.lock_screen_line_hint`, `notifications.show_*`), strangers asking first, a bug
report's privacy, and the generic Web Push words (`src/relay/handlers/msg_handlers.rs`). Under "What
nobody can protect, and why" it names which limit is a law (a court order where the server's
computer is) and which a platform holder's rule (browsers deliver notices only through their
maker's service). Both apps link it: the first run's welcome step (in the desktop app, a window
over the setup, `bottom_strip::open_library_doc`, so it never leaves the setup; on the website, a
new tab) and first on Settings > Safety (`src/gui/pages/safety_what_is_protected.rs`,
`web/chat/chat-privacy.js` `protectedPageSafetyHtml`). Tests: `safety_what_is_protected_tests.rs`,
`title_language_tests.rs` (the welcome's link), `scripts/tests/what-is-protected-web.test.js`
(which also refuses an algorithm name or the retired account words on the page); snapshot
`first_run_what_is_protected`.

## Questions only the operator can answer

1. **Which door do people use in the first weeks: the phone app or the website?** Recommendation:
   the website (added to the home screen) for people on prepaid data only, the app for anyone with
   Wi-Fi, while C1 to C3 close; native stays the product. **Open (2026-12-08):** no answer found in
   the journal, PRIORITIES or the design docs.
2. **How often should a phone on mobile data be offered an update?** Recommendation: at most one
   program update a week on mobile data, any security fix at once, with the person able to choose
   "every release"; Wi-Fi keeps every release. **Answered 2026-11-30: not yet.** "While I'm still
   the only person using it we'll keep updating frequently so I can always test what's the
   latest." The pace is chosen once real people install the app (C2 (a)).
3. **Who runs and owns the village server, and does it link to united-humanity.us?**
   Recommendation: you hold the owner role at first, with a named village successor (the owner
   hands it on in Server Settings) and two or three village moderators; link it at tier 2 as your
   own server, sharing #global and #feedback, with #local kept to the village. **Partly answered
   2026-11-30:** a trusted local administrator in the Philippines starts the server and teaches
   others; if it is set up there, that person owns it; if the operator pays for one in Singapore or
   similar, he owns it with that person as admin; more admins and moderators after (the journal).
   Whether it links to united-humanity.us, and how, is still open; on 2026-12-01 he said no such
   server is set up or paid for yet.
4. **Singapore or the Philippines for the server?** Recommendation: decide after the dated legal
   findings of this wave (phlaw's, in `docs/reference/findings/`); technically either works, and a
   server in the region shortens every call that passes through its forwarder. **Open.** The four
   findings are written (2026-11-30, among them
   [the Data Privacy Act](../reference/findings/2026-11-30-philippines-data-privacy-act.md) and
   [Singapore's PDPA](../reference/findings/2026-11-30-singapore-pdpa-hosting.md)); the journal reads
   them as favouring a server in the Philippines run by a named local person (one regulator, not
   two), and the operator's answer to question 3 covers either place.
5. **How do people install the app after Google's verification goes global in 2027?** The choices:
   a free Limited Distribution registration (up to 50 authorized phones, rung A3), each person
   going through the one-time advanced flow with its 24-hour wait, the website, or the paid Full
   Distribution registration. Recommendation: the free registration for the first 50 phones and the
   website for everyone past them, until you decide otherwise. **Open:** no answer found.
6. **Should Stay connected be offered in the first run on a phone?** Recommendation: yes, asked
   once in plain words (a notice stays in the bar, some battery), still off unless chosen.
   **Decided by the orchestrator on 2026-11-30 on this recommendation** (the journal), not put to
   the operator; built (C1 (a)).
7. **Delivered and read marks?** Recommendation: a "sent" mark for everyone now (C8a); read marks
   later, off by default, shown only between two people who both turned them on. **Decided by the
   orchestrator on 2026-11-30 for now:** a sent mark (built, C8 (a)) and no read marks; not put to
   the operator, so read marks stay his call.
8. **Should a village decide by one member, one vote among an organisation's members?**
   Recommendation: yes, through organisation decisions (O1); leave the server-wide trust-weighted
   vote as it is, and keep money (a Solana stake) out of any village vote. **Answered 2026-11-30:
   yes,** one member, one vote, with no money ("That's good for now."); on 2026-12-07 he added that
   each organisation chooses a minutes book or none, none by default (O1); since 2026-12-10 every
   organisation keeps a minute book (O1).
9. **Should the server's default "who can reach me" stay Friends on a village server?**
   Recommendation: keep Friends (safe by default) and make adding a friend one step (C6), rather
   than a new "anyone on this server" level that lets every stranger on a shared server in.
   **Decided by the orchestrator on 2026-11-30 on this recommendation** (the journal), not put to
   the operator; Friends stays, and Add on a person's card (C6) is the one step.
10. **Is there a Tagalog or Cebuano volunteer?** Recommendation: English first; build the
    translator's view (F1) once C1 to C8 are in, so a volunteer has a page to work from. **Open:**
    no volunteer named; the translator's view is not built.
