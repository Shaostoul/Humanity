# Chat that respects prepaid data and weak connections

Built 2026-11-30, gaps C7 and C8 of [mobile-pilot.md](mobile-pilot.md): a village on cheap
Android phones and prepaid mobile data, where the connection comes and goes. Four pieces, each in
both apps (the native app first, the website its mirror). No read marks this round (the pilot's
question 7: whether someone read a message is theirs to tell).

## 1. Pictures at phone size

Before a picture leaves, the attach step makes a new one at phone size and says what it will send:
"Goes at phone size: 310 KB, 1600 by 1200 pixels. The original is 4.2 MB.", why, and a "Send the
original" switch (off by default).

- **The size, and why.** At most **1600 pixels on the longest side, a JPEG at quality 80**. Phone
  screens are about 720 to 1440 pixels across, so 1600 is still sharp on any of them with room to
  zoom a little; quality 80 is where a JPEG's blocks are hard to see while the file is a small part
  of a camera's (a 4000 x 3000 photo of 4 MB comes out near 300 KB, which is what the sender pays
  and what each friend who opens it pays again). A picture with see-through parts stays a PNG.
- **Hidden details.** The new picture is drawn from the pixels alone, so nothing that rode in the
  original goes with it: where it was taken, the camera, the time. The camera's "this way up" mark
  is applied to the pixels first, so a photo taken sideways arrives standing up. The step says so
  ("At phone size a new picture is made, so none of its hidden details go with it."); the
  "Remove location and camera details" switch applies to the original only. The copy goes
  without a second strip ("clean by how it was made"), so it must carry nothing of its own
  either: the desktop's JPEG encoder writes none, but a browser's canvas adds its own colour
  profile (Chromium: Skia's 456-byte sRGB, its copyright "Google Inc. 2016", in every JPEG and
  WebP it saves), so the website runs the copy through `/shared/strip-metadata.js` and sends the
  original through the attach step if the strip cannot read the copy through (BUG-477). A
  standard sRGB profile is not named as harmless: colour profiles go in every format (BUG-442),
  and this one would tell each recipient which browser sent the picture.
- **Left alone** (sent as before, cleaned as every file is): anything that is not a still JPEG,
  PNG or WebP (an animated GIF, PNG or WebP would lose its movement; a HEIC the app cannot decode;
  every file that is not a picture), a picture already within 1600 whose new copy would not save a
  quarter (each new JPEG loses a little, so it is not done for nothing), and one over 40 MB or 50
  megapixels (a cheap phone's memory).
- **Memory: a budget that fits a 2 GB phone** (2026-11-30 review, finding 3). A picture file says
  how big it is and a decoder believes it: a 600 KB PNG whose colour profile was a packed stream of
  zeros unpacked to 1.1 GB inside image 0.25's `PngDecoder::new` (no limits at all) before any size
  check. Now every picture is decoded through the one helper the relay shares,
  `humanity_protocol::picture_decode` (the phone-size copy, a received picture in
  `image_cache.rs`, a video's poster; BUG-442 folded the chat's own helper into it): a PNG is
  stripped to the metadata allow-list (its packed colour profile and text gone) before any decoder
  sees it; every decoder has limits (no side over 16,384, no allocation over the budget); the sides
  are read from the header before anything is unpacked; and a picture whose pixels would take more
  than the budget is not decoded: 64 MiB for a picture from anyone else, **160 MiB**
  (`OWN_PHOTO_DECODE_BYTES`) only for the person's own photo being made smaller (a 50-megapixel
  photo at 3 bytes a pixel is 150 MB; a typical 12-megapixel photo 36 MB). The copy is made small first and turned
  "this way up" after, with a thumbnail that averages into the small picture directly, so there is
  no second full-size buffer: with the file (at most 40 MB) and the copy (about 20 MB at most), one
  picture peaks near 220 MB, within what a 2 GB phone keeps for the app in front. The website
  counts a picture's pixels from its header (`headerSize`: a PNG's IHDR, a JPEG's frame header, a
  WebP's VP8/VP8L/VP8X) before `createImageBitmap`, and one it cannot read is not decoded.
- **Size limits.** A picture over the server's limit is let through to its attach step, where the
  phone-size copy is what the limit is held to; "Send the original" is then off and says why. A
  picture in a direct message over the private limit goes through the server at phone size
  rather than device to device (both apps open is a poor way to send a photo). Android's picker
  copies such a picture too (up to 40 MB).
- **Where:** native `src/gui/pages/chat/attach_shrink.rs` (on the attach step's worker,
  `attach_step.rs Looking::of_picked`), `attach_android.rs` (`fits`, `copy_cap`); website
  `web/chat/chat-data-saving.js` (`shrinkPicture`, a canvas and `createImageBitmap(..., {imageOrientation:
  'from-image'})`), called from `chat-messages.js` (`phoneSizeFor`, the attach step). A pasted
  picture on the desktop is not made smaller (a PNG the app encoded itself, chosen on a computer).

## 2. Pictures on mobile data

Settings > Privacy, Files in messages, **"Pictures on mobile data": Load them, or Tap to load (the
default)**. With Tap to load, while the connection costs data, every picture in the chat waits
(rooms' too, and my own: each one costs data to load), showing its name, its size and a Load
button; nothing of it is fetched until Load, which lets that one picture in.

- **Native:** Android's own answer, `ConnectivityManager.isActiveNetworkMetered` ("true if large
  transfers should be avoided"), the same check the updater asks (`UpdateInstall.metered`,
  humanity_core `android_jni::network_metered`). Unknown counts as metered, as the updater counts
  it. Asked again at most every 5 seconds (the network changes as the person walks), every frame
  with reuse off (the Dev page, `HUMANITY_NO_REUSE=1`). A desktop is never metered. A room
  picture's size is not in its message, so its server is asked with one HEAD request (a few hundred
  bytes); a direct message's picture carries its size in its marker.
  `src/gui/pages/chat/attach_mobile_data.rs`, `attach_view.rs` (`Show::AskMobileData`), `rows.rs`,
  the setting in `src/net/files_policy.rs` (`MobileDataPictures`) and
  `src/gui/pages/files/in_messages.rs`.
- **Website:** the browser's Network Information API: Save-Data turned on, or a cellular
  connection. Where the browser does not say (Safari and Firefox have no such API) pictures load
  as before: the website cannot tell, and a guess would hide every picture from everyone on
  Wi-Fi. Room pictures on the website already wait for a tap; on mobile data their placeholder
  also says the name and size. `web/chat/chat-data-saving.js`, `chat-dms.js`
  (`privateFileOnMobileData`), the setting row through `chat-privacy.js`.
- **Not covered yet:** a public video's poster picture (at most 128 KB) and a Media item's card
  still load by themselves; a picture already loaded once stays loaded for the session.

## 3. The sent mark

A small check mark (U+2713, in the green of what went well since 2026-12-25: gray, the operator read it
as "verified") beside the time of each message of mine **the server has**:
a room line whose copy came back from the server (or came as history), a direct message the relay
answered `dm_put_ok` for (the recipient's put now carries a `ref`, relay
`handlers/dm_answer.rs`). It carries words for a screen reader ("Sent: the server has this
message.") and a hint by key (`chat.sent_mark_hint`). Never on the scratch pad (nothing leaves it)
or a group's line. Native `src/gui/pages/chat/outbox.rs` (`shows_mark`, `draw_mark`, drawn by
`rows.rs` left of the time pill); website `web/chat/chat-outbox.js` (`mark`), from `app.js`
`markLineSent` and the DM rows.

## 4. The outbox

A message written while the connection is gone is kept, reads "Waiting to send. It goes when you
are connected again.", and goes when the connection returns, in the order written, once each.
Before this an offline DM was refused ("Not connected; DM not sent.") and an offline room line on
the desktop was shown as posted and never went; the website disabled the message box.

- **A direct message is sealed when Send is pressed**, and its two sealed `dm_put` frames (the
  recipient's, sealed to their checked key card, and my own copy, sealed to my key) wait in the
  device's DM store. **Only the sealed form is ever kept, and that outbox survives closing the
  app** (`net/dm_store.rs OutboxDm`; the website's `chat-dm-store.js keepOutgoing`, in its
  encrypted meta box). Why keep it across a restart: a phone ends a backgrounded app whenever it
  likes, and a village person whose data ran out may top up the next day; their messages must
  still go. Why that is safe: the puts are sealed, and the store file itself is encrypted with a
  key from the recovery phrase; the words were already kept there as the conversation's history,
  as every sent message's are. Sealing offline uses the key card pinned on this device.
- **Answers.** `dm_put_ok` is the sent mark; `dm_put_refused` is "Not sent" with the relay's reason
  (`rate`: too many at once or today's limit for people who have not added you; `reach`: they take
  messages only from people they chose; `size`; anything else), kept in the store so it still says
  so after a restart, with "Edit and send again". A message that went on a connection that closed
  before its answer goes again on the next connection (once there), and so does one on its way
  when the relay says the connection skipped frames (`resync`, docs/BUGS.md BUG-466: the answer
  may have been among them), on the same connection; the recipient's app keeps a
  message once however many copies arrive (it drops a repeat by the message's own signature).
  The waiting ones go once the new connection's mailbox was read, at the background pace the
  friendship passes keep; one the person sends now waits its turn behind them at that same pace.
- **Nothing that waits goes to somebody blocked since** (2026-12-24, BUG-437), not after an Unblock
  either: it reads "Not sent: you blocked them." (`outbox.rs drop_blocked`, `chat-outbox.js dropBlocked`;
  [blocking-and-safe-mode.md](blocking-and-safe-mode.md) 10d).
- **Nothing goes before the socket has signed in** (2026-11-30 review, finding 2). The relay drops
  every frame but the identify until it answers it, so a message sent in that window was lost
  while the app counted it as on its way ("Sending..." until the connection dropped). Native gates
  on `ws_identified`, the website on `ws._identityAccepted` (its first `peer_list`); a room line
  written in that window waits like one written offline.
- **The relay's pace for direct messages** (finding 4). The relay takes a burst of 8 puts to
  others, refilled one a second, one per 5 s for an account under ten minutes old
  (`relay/handlers/dm_rate.rs`), and refuses a put over it. Every background put in an app draws on
  one budget: native `net/put_pacer.rs` (the outbox, the friendship-pass sweep and organisation
  mail), and the website's `chat-outbox.js` pace, which the pass sweep reserves from
  (`reservePace`). 6 puts at once, then one a second; a message is 2 (only the recipient's is
  counted). Pressing Send does not skip it. A `rate` refusal is never "Not sent": the message
  stays in the outbox, the budget is spent, and it refills at the new-account pace (one message
  per 5.5 s) for the relay's ten-minute window, so the refused one goes again.
- **A room line is not sealed** (a room is public), and no unsealed message is ever written to
  disk, so **a room line waits only while the app runs**, signed when it was written, and goes once
  the socket has signed in again, to the server the socket dials (not the Settings address field,
  which can hold one being typed).
- **The relay's pace for room lines** (finding 1). The relay lets a line through once at least one
  whole second has passed since the sender's last, counting whole seconds, and a line sent later
  than its wait starts its Fibonacci steps (1, 1, 2, 3, 5 s...) again; an account under ten minutes
  waits 5 s (`relay/handlers/chat_rate.rs`). So lines that waited go **one at a time**, each after
  the last one's echo, 2.2 s apart (6.2 s for a new account). The app does not know an account's
  age; the relay's `too_fast` answer to a line tells it.
- **A line that came too soon goes by itself** (2027-01-01, BUG-949). The relay's refusal names the seconds until it
  takes the same line: `chat_refused` with `wait_s`, for `too_fast` and for `new_account_wait` (an identity's first
  minute in public rooms). The app puts the line back first, counts down under it ("Sends by itself in 42 s") and
  sends the same frame a second after that time. A refusal without `wait_s` is for good: "Not sent", with why. The website does the same, and keeps a waiting
  line for a room anyone reads in the tab's own storage (`humanity_lines_waiting`) until it went, so a reload does not lose it; older than ten minutes it
  does not go by itself, and stands there "Not sent" with its words. A room drawn again shows the lines that wait.
  A command (`/users`) has no line to count down under, so the relay says its wait in words. A line the person writes while lines wait, or within the pace, waits behind them.
- **Where:** native `src/gui/pages/chat/outbox.rs` (`keep_dm`, `keep_line`, `pump` every frame from
  `engine/frame_ws_poll.rs`, `on_answer` from `engine/put_answer.rs`), the send path in
  `src/gui/pages/chat.rs send_composed_content`, the row states in `line_limit.rs`
  (`LineSend::Waiting`) and `engine/dm.rs reload_dm_channel`; website `web/chat/chat-outbox.js`, the
  send paths in `chat-ui.js sendComposedContent` and `app.js sendMessage`, the flush when the
  mailbox was read and `socketGone` on close in `app.js`. On the website the conversation a line goes
  to is settled as Send is pressed, before any wait, and a message is drawn once (BUG-749, BUG-752).

## Tests

Native: `attach_shrink_tests.rs` (a real phone's Exif inside a 4000 x 3000 JPEG comes back
1600 x 1200 with no Exif segment; a sideways photo stands up; what is left alone),
`attach_android_tests.rs` (`fits`), `attach_mobile_data_tests.rs` (a DM's and a room's picture
wait on mobile data with name, size and Load; on Wi-Fi they load), `outbox_tests.rs` (through the
real send path: offline DMs wait and go once in order on reconnect; an unanswered one goes again
once; a refusal says not sent and why, across a reload; an offline room line waits in memory and
goes once; the mark is drawn only on my messages the server has). Website:
`scripts/tests/chat-outbox-web.test.js`, `chat-data-saving-web.test.js`, and
`chat-data-saving-browser.test.js` (the canvas in a real headless Chromium: a GPS-tagged photo
comes back with no Exif; boots a browser, so run by hand).

The 2026-11-30 review's fixes, each seen red against the outbox as merged: a burst of room lines
and a burst of DMs (with a press in the middle) run against the relay's own limiters (native calls
`chat_rate::RateLimitState` and `dm_rate::DmRateLimits`; the website's test reads their constants
from the relay's source), for an established account and one under ten minutes old; Send pressed
in the sign-in window sends nothing; a PNG whose profile unpacks to 16 MB from about 16 KB is made
at phone size, opened as a received picture and as a poster holding under 1 MB at once (a
counting allocator in `attach_shrink_tests.rs`); the website never decodes a picture whose header
says 20000 x 20000; the website's pass sweep spends the outbox's budget (`friend-pass-web.test.js`).

## Open items

- **Duplicates after a lost answer** (review finding 5). A message whose answer was lost goes
  again on the next connection; the recipient drops the repeat by its signature, but the resend
  spends another token (and a stranger's knock), and if it is then refused, "Not sent" shows for
  a message the recipient has, and "Edit and send again" makes a real second copy. A `rate`
  retry also sends my own copy again (my other devices drop the repeat). The fix is a relay-side
  answer for a put it already holds (by the sealed copy's hash).
- **A line held by the pace while connected reads "Waiting to send. It goes when you are connected
  again."**: the words are for being offline; a line waiting a few seconds for the pace or for
  sign-in would read better as its own words.
- **No cap on the outbox's size**, and `not_sent` is never pruned; the native pump copies the
  outbox each frame while answers are pending. A cap with words when it is reached is wanted.
- **Website DM "Not sent" has no "Edit and send again"** (native has it); website
  `deleteConversation` does not purge the outbox; website `keepDm` writes the history before the
  outbox (a narrow window).
- **Switching servers by un-parking a connection** keeps `went`, and a parked socket's
  `dm_put_ok` is never handled.
- **Native HEAD size asks** start one OS thread per picture, uncapped.
- **Room lines on the website** are tagged with no server: they go on whichever socket is signed in
  next (the desktop tags each with the server its socket dials).
