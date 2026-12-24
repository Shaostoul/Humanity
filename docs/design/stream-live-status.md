# Social links, "streaming live now", and watching on in-game screens

**Status: rungs 0 and 1 built (2026-11-29). Rungs 2 to 5 planned; the decisions they wait on are at
the end, each with a recommendation.**

The operator, 2026-11-29: "I have a lot of social media accounts and accounts on other websites.
It'd be nice to have one place to link them all. Especially if it can be used to track when people
are streaming on other platforms like Twitch/Youtube/Rumble. That way people get the "streaming live
now" status and a link to view them. Best if they can be watched on in-game displays."

The research this plan rests on is the dated finding
[`docs/reference/findings/2026-11-29-stream-live-status.md`](../reference/findings/2026-11-29-stream-live-status.md)
(how Twitch, YouTube and Rumble let anyone know a channel is live, what their terms allow, and how
their players may be embedded). Watching inside the app is the agreed embedded-browser route,
[`embedded-browser.md`](embedded-browser.md); the Watch page is [`studio-watch.md`](studio-watch.md).
Where a sentence below says what a platform allows, the finding's ID (TW-, YT-, RU-) is the source.

## 1. What a person gets, in the end

- **One list of every account they have elsewhere**, any site at all, on the Profile page (both apps).
  Known sites show their name and icon; anything else is a plain link. Each link is public or kept
  for friends, chosen per link.
- **"Streaming live now"** beside their name in the member list and on their profile card, with a
  **Watch on Twitch** (or YouTube, Rumble, Kick...) button for each channel they stream on.
- **Watching in the game**: pick a live person on an in-world screen (a monitor in your home, a
  screen in a shared space) and their stream plays there, in the platform's own player with its
  adverts, the way the platform allows embedding.
- Nobody, the server included, learns who watches whom, and no viewer's app asks any platform
  anything until that person presses Watch.

## 2. The rungs

### Rung 0, built 2026-11-29: the links are kept (BUG-436)

- **The shape** (`crates/humanity-protocol/src/profile_links.rs`, twin `web/shared/profile-links.js`,
  shared answers `scripts/tests/fixtures/profile-links-v1.json`): a link set is
  `{"links":[{"url":"https://...","stream":true}],"live":<ms>}`. Links are `https://` only, plain
  ASCII, at most 256 bytes each, 50 to a set, 2,048 bytes a set (the profile's links limit was 1,024
  until this rung). An address with a name or password before its host
  (`https://twitch.tv@evil.example/`) is refused, and so is a set naming a key twice or holding a
  live time not written as a whole number from 1 to 2^53 - 1 (both apps refuse exactly the same
  texts). The add box puts a typed address with other letters in its plain form through the WHATWG
  URL parser both apps use (`url` in Rust, `URL` in the browser).
- **Two sets per profile.** `socials` is the public set: everyone on the server sees it, and it is in
  the copy of the profile that the person's own app signs for the servers linked with theirs
  (`profile_copy.rs`). `socials_for_friends` is new (the relay's `profiles.socials_for_friends`
  column, added by `ALTER`): the server shows it only to someone presenting the person's friendship
  pass, and it is in no copy that leaves the server. A save that leaves it out keeps what is stored.
- **Each link has its own Friends only box, and a new link starts ticked** (safe by default,
  2026-10-09: people open up what they want).
- **Recognised sites are data**: `data/social/sites.json` (24 sites at first: the streaming ones,
  the social networks, code hosts, the support sites, music). Each gives a name, a neutral icon both
  apps draw, the hosts its addresses use, and where it has one shape of profile address, how to make
  the link from a name typed on its own. Adding a site is a data edit; the desktop reads the file
  again when it is saved.
- **Real logos, 2026-11-29** (the operator: "Let's use their real icons. It'll be better for the
  users that they see the real icons."; what each brand allows, quoted and dated:
  [`2026-11-29-brand-logos-for-profile-links.md`](../reference/findings/2026-11-29-brand-logos-for-profile-links.md)).
  19 sites' logos from Simple Icons 16.39.0 sit in `assets/icons/brands/` (provenance and checksums
  in its `SOURCE.md`; each a trademark of its owner, outside the project's licences, `LICENSING.md`).
  Each site's `logo` in the sites file names its file and the one colour its owner's rules ask for
  (data, never a theme token: the brands forbid recolouring). **Every mark, logo or neutral icon, is
  drawn on one tile the same size on both apps** (the operator: "Let's make sure they're all the same
  size pixel wise."): the file's `logo_tile`, 36 pixels square with the mark 30 pixels in its middle
  on white, which meets every drawn brand's minimum (Instagram 29 by 29, Spotify 21, YouTube 20 high,
  Facebook 16 wide), and the words beside it stand half a mark from the mark. Desktop
  `widgets::logo_tile` (resvg, the emoji pack's rasteriser), website `HosProfileLinks.tileHtml` with
  `web/shared/logo-tile.css`; which mark a link gets is `profile_links::mark`, shared through the
  fixture's `marks` rows. The brands' conditions are data too: YouTube's logo only on a channel
  address (a video gets the neutral icon), Facebook's never beside the word "Facebook" (beside a logo
  the row says the person's handle, as Twitch asks for its Glitch "followed by your channel name"),
  Mastodon's only on the Mastodon servers listed. **TikTok, GitLab and LinkedIn** show the neutral icon
  with their rule in words on the link's row (the platform's rule, not a law), **Kick and Bandcamp**
  the neutral icon with "not yet checked" until a person reads their pages, and **SoundCloud**, whose
  seven-bar Cloudmark is allowed only from 48 pixels, the neutral icon saying so. The four
  hand-drawn look-alikes (Twitch, YouTube, GitHub, Discord) are gone from both apps.
- **The old shape is gone**: the website's fixed boxes (X, YouTube, Twitch, GitHub, Discord,
  Instagram, TikTok, Mastodon, LinkedIn, a portfolio, Ko-fi, Patreon) and the relay's key-by-key
  checks of them. No compatibility code (nobody uses the platform yet); a profile still holding the
  old shape reads as no links and is never sent back.

### Rung 1, built 2026-11-29: the person says "I'm live" themselves

- The person marks a link **I stream here** and turns on **I'm live** (Profile > Streaming, and the
  Studio page's right panel on the desktop). The time goes into the set that holds a stream link
  (public first), so the claim is **signed**: it travels in the public set, which is in the Dilithium3
  copy their own app signs for linked servers, and on their own server it arrives over the socket
  their key signed in on.
- It shows for **12 hours** (`LIVE_SHOWN_FOR_MS`), or until they turn it off, so a forgotten switch
  fades by itself. A server refuses a live time more than an hour ahead of its clock, and no app
  shows one further ahead of its own, so nobody is shown live for more than about 13 hours. Both
  apps hold the same numbers through the shared fixture.
- The member list's live times come from one query over the profiles each time the list is sent
  (`storage/profile.rs live_times`, a scan for rows whose public set says live). That list already
  reads every member's row and each one's key card, so one more scan costs little beside it; at
  thousands of members the whole list is the cost that grows first, and rung 5 replaces it with a
  small `user_live` change.
- **The profile card** (both apps) says "Streaming live now" with Watch on <site> for each stream
  link, and lists every link the viewer may see, friends-only ones marked. On the desktop the card
  asks the server for the person's profile as it opens, with their friendship pass when held.
- **The member list** (both apps) shows a LIVE badge. The relay adds each member's PUBLIC live time
  to the member list it sends (`UserInfo::live`, one query per list, `storage/profile.rs
  live_times`), and sends the list again when a save changes it. A live time kept for friends never
  reaches the list.
- **Watch on <site>** opens the platform's page in the system browser (desktop) or a new tab (website).
- **No platform is asked anything.** The finding: a person stating their own status with a link to
  their channel engages no developer agreement, no automated-access clause and no caching rule
  (finding, "Certain", last item; TW-11 for naming the platform).

### Rung 2: "Live elsewhere" on the Watch page, and on in-game screens

- The Watch page lists the people live elsewhere (from the member list's live times) beside the
  streams going through the server, each with Watch.
- **On an in-world screen**: choosing a live person loads their stream in the embedded browser host
  (`embedded-browser.md`, "What the next increment would be", steps 1 to 3: the shared-memory
  `ScreenProvider`, the shipped host process, the watch page served by the app itself). The
  platform's own player, unobscured, adverts intact, at least 400 x 300 for Twitch (TW-13, TW-15)
  and 200 x 200 for YouTube, which also allows one autoplaying player per screen (YT-14, YT-15). The
  page renders at its own pixel size whatever the in-world distance, so the minimums are met; a
  screen mostly blocked from view pauses or mutes (the finding's careful reading of "obscured").
- **What cannot play yet, said on the screen** (the standing rule on laws, patents and platform
  rules): Twitch video needs H.264 and AAC, which the official Chromium embedding builds do not decode
  (a PATENT limit, `2026-09-19-video-codec-licensing.md`), so a Twitch screen says why in words
  rather than showing a blank, with Watch on Twitch to open it in the browser. Whether YouTube and
  Rumble serve every viewer a format the official builds decode is measured when the host ships.
- Twitch embedding needs `parent=<domain>`; the project's spike saw `localhost` accepted while
  Twitch's written rule asks for SSL (finding, "Where sources disagree"). YouTube asks a desktop app
  to send `Referer: https://<app id>` and to prefer an OS web view "when available" (YT-13, unknown 5).
- Cost: the host process is opt-in and its runtime is never bundled (the 2026-09-18 amendment). It
  starts only when someone presses Watch on a screen; one decoded stream is about the measured cost
  of the spike (0.064 ms of GPU for the upload, `embedded-browser.md` section 6).

### Rung 3: the streamer's own app confirms it (automatic, still the streamer's claim)

- **Twitch**: the streamer signs in to Twitch once through a Public client (device code, or PKCE
  since 2026-11-25), no client secret anywhere (TW-3); their app subscribes over EventSub WebSocket to
  `stream.online` / `stream.offline` for their OWN channel, which costs nothing because they
  authorized the app (TW-5 to TW-7). When Twitch says they went live, their app turns I'm live on
  (signed, as rung 1), and off when the stream ends.
- **Rumble**: the streamer pastes their Live Stream API address, which carries their stream key and
  is therefore a password-grade secret (RU-1). It is kept in their vault, never sent to any server,
  and polled from their own computer while the app runs; `"is_live": true` turns I'm live on. Rumble
  invites creators to use that address "however you want" (RU-3).
- **YouTube**: no route for the open-source app on its own as the policies are written (YT-6), so
  YouTube stays self-declared at this rung.
- While confirmed, the app renews the time every hour and the window for a confirmed claim can drop
  from 12 hours to 2 (a heartbeat), so a crashed app's claim fades quickly.
- Cost at any scale: one check per streamer, on the streamer's own computer. Nothing per viewer.

### Rung 4: a server checks, where its operator chooses to (optional, per server)

- **Twitch**: a server operator registers their own Twitch app (each app its own Client ID, TW-8) and
  enters its ID and secret in Server Settings (GUI-first; the secret lives in the server's
  configuration, never in the code). The server asks `Get Streams` for the stream links of its
  members (100 channels a call, a token bucket the docs show at 800 a minute, TW-1 and TW-4), or takes
  EventSub webhooks on its public HTTPS address (TW-6). Results kept at most 24 hours (TW-10).
- **YouTube**: the operator's own Google project and API key (YT-6), WebSub as the trigger where it
  fires and `videos.list` (1 unit) to confirm, within 10,000 units a day; `search.list` is capped at
  100 calls a day (YT-1, YT-2). Data kept at most 30 days and kept current (YT-9).
- **Rumble: never** (only the creator may check, RU-1, RU-2).
- A server shows its own checks only to people on that server. It never passes Twitch's or
  YouTube's answers to linked servers (Twitch's re-syndication clause, TW-10 and unknown 7): what
  crosses servers is only the person's own signed claim.
- The badge says which it is: "Says they are live" (the person's claim) or "Live, checked by this
  server".

### Rung 5: scale

- At thousands of members, re-sending the whole member list on every live change is the cost that
  grows first. The list then carries a small `user_live` change (name and time) instead of itself.
- A server whose members stream a lot batches its rung 4 checks: one `Get Streams` per 100 stream
  links per interval, the interval in Server Settings.

## 3. Who checks: the choice and why

| Who checks | Privacy | Cost at many users | Rules | Verdict |
|---|---|---|---|---|
| Each viewer's app | Tells the platform who watches whom | Grows with viewers x channels; Twitch caps a user token at 10 unauthorized channels by WebSocket (TW-7); every viewer needs a Twitch account (TW-3) | YouTube impossible as written (YT-6) | **No** |
| The streamer's own app | Reveals nothing about viewers | One check per streamer, on their own computer | Twitch fine with a Public client; Rumble invited (RU-3); YouTube not as written | **Yes: rung 3** |
| The server | Reveals the members' stream links to the platform, not who watches | Batched (100 per call on Twitch) | Fine with the operator's own credentials; never federate the answers | **Optional: rung 4** |
| The person, by hand | Reveals nothing | One profile save per go-live | No permission needed | **Yes: rung 1, built** |

## 4. Privacy, in one place

- A link kept for friends is shown only to someone holding the person's friendship pass, on the
  server where the pass was given, and is in no copy for other servers. The pass is checked against
  every key the person's name is registered to, so it works while they are offline and whichever
  of their devices gave it. Withdrawn by the key that gave it (any device holding that key), it
  unlocks nothing, here and at every gate that asks for a pass (messages, trades, calls), whatever
  names that key later gains or loses; a device linked under the name with a key of its own never
  takes back another key's pass. So Unfollow and Block on one device leave the passes the person's
  other devices gave standing, and both apps say so where those buttons are (BUG-437); the
  person's devices telling each other is part of the device cards, rung 1 of
  docs/design/dm-forward-secrecy.md.
- A profile is kept only under a name registered to the key saving it. A placeholder name
  ("Player", "Anonymous", "DesktopUser_1234") is registered to nobody: a save under one is refused
  in plain words (choose a name first), the app neither asks for nor sends a profile under it, and
  no copy of a profile is handed to a socket whose key the name is not registered to (the critic's
  review of 2026-11-29 found the one row under such a name, location, privacy map and links kept
  for friends included, readable and wipeable by whoever signed in under it). No device is linked
  into a placeholder name or a name the asking key does not hold, and opening the server's
  database removes anything kept under a placeholder name (the second review).
- A name given up (an admin's /name-release, /gc, a kick, the last device revoked, an erase, every
  name an erased key held) takes its profile and its link codes with it, so the next person to
  register the name gets none of it and no earlier code links a device into it; whoever still sits
  signed in under it is signed out (an erased account too), and cannot take the name back for a day
  after an admin's release; a save racing the release keeps nothing (the name is checked in the
  write itself); and the member directory shows a profile only under the key the name is
  registered to now. A device is revoked only by another device holding the name, by plain prefix.
- A copy of someone's public profile held elsewhere is narrowed to what they show now: served
  without a link since moved to friends only, not passed on while it shows more than they allow,
  and their next connect is asked to sign the narrower copy.
- Two devices' edits of the links are put together link by link and setting by setting (friends
  only, a stream), never one device's whole list or whole link over the other's, and a link in both
  sets at once is refused, so a link moved to friends only on one device cannot turn public again
  through another. The apps do this with a copy that arrives while they edit, and the server does
  it in the save itself with the copy each save says it started from, so two saves in flight at
  once both keep their links (`profile_links::merge_three`, storage/profile.rs `save_profile_as`).
- A link is plain ASCII: a host in another script is kept as `xn--...` (the add box makes that
  form), and invisible or right-to-left marks are refused, so one address can never look like
  another on a card.
- The live badge comes from the server's member list or the person's profile, never from a viewer's
  app asking a platform. A viewer's app contacts a platform only when that viewer presses Watch, or
  chooses a stream for an in-world screen.
- No preview frames, thumbnails or "is it live" pings are fetched in the background for anyone.
- A Rumble Live Stream API address (rung 3) is a secret: kept in the person's vault, warned about if
  pasted anywhere else, never sent to a server.

## 5. Decisions the operator must make before rungs 2 to 5

1. **Register a HumanityOS Twitch app (rung 3).** A Public client: its Client ID goes in the open
   code (Twitch allows that, TW-8), no secret exists. Registering accepts Twitch's Developer
   Agreement, a contract that is his to accept. **Recommendation: yes**, under a project account,
   when rung 3 is fenced; it is free and it is the only Twitch route that needs no server and no
   secret.
2. **YouTube: per-server keys, or self-declared only.** The open-source app cannot carry a YouTube
   key (YT-6). **Recommendation: self-declared for everyone, plus an optional key a server operator
   enters in Server Settings (rung 4)**; and ask YouTube's API compliance team in writing whether a
   person may bring their own key to the desktop app (the finding's unknown 4, free, weeks).
3. **Rumble: write for permission.** Embedding by third-party apps, the oEmbed endpoint, and whether
   the Platform API reports live status are all unanswered, and any automated access needs "prior
   written permission" (RU-2). **Recommendation: write the letter** (free); until Rumble answers,
   Rumble stays self-declared or the creator's own address (rung 3), and a person pastes Rumble's own
   embed code rather than the app looking it up.
4. **Ship the embedded browser host for in-game watching (rung 2).** It is the agreed route
   (2026-09-18) and an opt-in download. **Recommendation: yes, YouTube first** (its player falls back
   to formats an open build decodes, which the host's first measurement confirms), with Twitch's video
   limit named on the screen; settle the WebView2 question (unknown 5) by asking YouTube before
   YouTube embeds ship.
5. **The 12-hour window.** **Recommendation: keep it** for a claim made by hand, and shorten it to
   2 hours with an hourly heartbeat once rung 3 confirms automatically.
6. **New links start friends only.** **Recommendation: keep** (safe by default); a streamer unticks
   Friends only on their channel once, and the I'm live switch says when every stream link is
   friends only.

For decisions 1 to 3 (researched 2026-11-29): what the Twitch agreement commits the signer to, in
plain words with its red flags, is
[`2026-11-29-twitch-developer-agreement.md`](../reference/findings/2026-11-29-twitch-developer-agreement.md)
(among them: it already binds once Twitch's player is embedded, and rung 3's automatic "I'm live" may
count as sharing Twitch data, its unknown 1). Where to write to YouTube and Rumble is
[`2026-11-29-youtube-rumble-contacts.md`](../reference/findings/2026-11-29-youtube-rumble-contacts.md),
and the letters are drafted in
[`docs/outreach/drafts/2026-11-29-youtube-api-request.md`](../outreach/drafts/2026-11-29-youtube-api-request.md)
and [`docs/outreach/drafts/2026-11-29-rumble-api-request.md`](../outreach/drafts/2026-11-29-rumble-api-request.md).

### The operator's answers (2026-11-29)

- 1, the Twitch app, after the agreement's summary (its uncapped indemnity would fall on one
  private person, as the project has no legal entity): "Agreed. Let's not embed until things are
  better for us." So no Twitch app is registered and Twitch's player is never embedded; Twitch stays
  a "Watch on Twitch" link that opens twitch.tv, revisited when a legal entity can sign.
- 2, YouTube: "Guess we'll wait for later." The letter stays drafted; sending it needs a Google
  Cloud project, his legal name and address, and accepting YouTube's API terms first.
- 3, Rumble: he opened www.rum.group by hand (its robots.txt bars our agents): RUM Group Inc.'s
  footer lists only support@rumble.com and the Longboat Key address, no business or developer
  contact, so the letter goes to support@rumble.com, his to send.
- 4, in-game watching: yes as recommended, YouTube first (Twitch excluded by decision 1). He asked
  whether Twitch video can ever play in-game; the answer is the codec findings in
  embedded-browser.md (the picture through the operating system's own decoder, the sound the open
  problem, and the US H.264 patents expiring from December 2026).
- 5 and 6: "Sounds reasonable to start."

## 6. Where the code is

| Part | Desktop | Website | Server |
|---|---|---|---|
| The rules | `crates/humanity-protocol/src/profile_links.rs` | `web/shared/profile-links.js` | the same crate |
| Recognised sites | `data/social/sites.json`, read by `src/gui/pages/profile_links.rs` | the same file, fetched | not read |
| Editing | Profile > Social links, Streaming (`src/gui/pages/profile_links.rs`); Studio's right panel | `web/pages/profile.html`, `profile-app.js` | `handlers/profile.rs` checks, `storage/profile.rs` keeps |
| Saving | `own_profile.rs` `whole_update` | `web/chat/chat-profile.js` `buildProfileUpdate` | `profile_update`'s `socials`, `socials_for_friends` |
| Showing | the profile card (`chat/modals.rs`), the member list (`chat/right_panel.rs`) | the View Profile card, the people list | `profile_data`, and `live` on a member's row (`members`, `members_page`) |
| Icons | `src/gui/widgets/icons.rs` `social` | `web/shared/icons.js` | |

Tests: the shared fixture in both suites (`profile_links_tests.rs`, `scripts/tests/profile-links-web.test.js`),
the desktop editor and card (`src/gui/pages/profile_links_tests.rs`, `own_profile_tests.rs`), the
relay (`handlers/profile_tests.rs`: the rule refuses a whole update, friends-only links reach only
friends, the member list gets the live time at once; `storage/profile.rs`: a database from before
the column gains it).
