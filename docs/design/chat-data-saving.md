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
  "Remove location and camera details" switch applies to the original only.
- **Left alone** (sent as before, cleaned as every file is): anything that is not a still JPEG,
  PNG or WebP (an animated GIF, PNG or WebP would lose its movement; a HEIC the app cannot decode;
  every file that is not a picture), a picture already within 1600 whose new copy would not save a
  quarter (each new JPEG loses a little, so it is not done for nothing), and one over 40 MB or 50
  megapixels (a cheap phone's memory).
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

A quiet check mark (U+2713, muted) beside the time of each message of mine **the server has**:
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
  before its answer goes again on the next connection (once there); the recipient's app keeps a
  message once however many copies arrive (it drops a repeat by the message's own signature).
  The waiting ones go once the new connection's mailbox was read, at the background pace the
  friendship passes keep (the relay's burst of 8 puts); one the person sends now goes at once,
  after those written before it.
- **A room line is not sealed** (a room is public), and no unsealed message is ever written to
  disk, so **a room line waits only while the app runs**, signed when it was written, and goes once
  the socket has signed in again.
- **Where:** native `src/gui/pages/chat/outbox.rs` (`keep_dm`, `keep_line`, `pump` every frame from
  `engine/frame_ws_poll.rs`, `on_answer` from `engine/put_answer.rs`), the send path in
  `src/gui/pages/chat.rs send_composed_content`, the row states in `line_limit.rs`
  (`LineSend::Waiting`) and `engine/dm.rs reload_dm_channel`; website `web/chat/chat-outbox.js`, the
  send paths in `chat-ui.js sendComposedContent` and `app.js sendMessage`, the flush when the
  mailbox was read and `socketGone` on close in `app.js`.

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
