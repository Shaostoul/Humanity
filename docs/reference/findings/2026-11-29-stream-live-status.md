# Knowing that someone is streaming live on Twitch, YouTube or Rumble, saying so, and playing it in the app

**Research date: 29 November 2026.** Every source below was read on that date. Each carries its
own published or last-updated date beside it, which is often older. Twitch added one of the two
secret-free sign-in routes this finding leans on four days before it was written (PKCE, 25 November
2026), and YouTube moved search to its own small quota on 1 June 2026, so if you read this later,
check those two first.

**I am not a lawyer. This is a reading of public sources, not legal advice.** Nobody qualified has
reviewed it. Developer agreements and terms of service are contracts, and how a court or a
platform's enforcement team would read them is not something this document can promise.

It extends [`2026-11-06-social-platform-apis.md`](2026-11-06-social-platform-apis.md) (its YouTube
YT-* and Rumble RU-* sections). What moved since that finding is listed under "What changed since
the 6 November finding" below; nothing here contradicts it. Related:
[`2026-09-19-video-codec-licensing.md`](2026-09-19-video-codec-licensing.md) (Twitch serves H.264
with AAC, which the official Chromium embedding builds cannot decode) and
[`docs/design/embedded-browser.md`](../../design/embedded-browser.md) (the agreed route for WATCHING
these platforms in the app: an embedded Chromium in a separate opt-in host process, the platforms'
own players and adverts intact). The design that will use this is
[`docs/design/studio-watch.md`](../../design/studio-watch.md) (the Watch page's "streams live now"
and its later external embeds).

## The question

How can an app or a server know that a given person is streaming live right now on Twitch, YouTube
and Rumble, may it show that ("streaming live now" with a link), and may it embed or play that live
stream inside its own app?

## The short answer

**A person saying "I'm live" themselves needs nobody's permission**: it uses no platform's API and
reads no platform's pages, so no developer agreement or automated-access rule is engaged. Checking
it automatically is where the platforms differ:

- **Twitch** has a clean, documented route (`Get Streams`, up to 100 channels per request) and a push
  route (EventSub `stream.online` / `stream.offline`). A server can do it with an app token, which
  needs a client secret the server keeps private. A public, open-source desktop app can also do it
  with NO secret, but only for a person who signs in to Twitch (a "Public" client using the device
  code flow, or since 25 November 2026 PKCE). The streamer's own app is the best fit: signed in to
  their own account, its push subscription to their own channel costs nothing.
- **YouTube** has a documented route (find the live video, then `videos.list` at 1 unit), but every
  call needs an API key or OAuth client, which YouTube's policies forbid embedding "in open source
  projects". So only a server (or a person's own Google project) can check. Search with
  `eventType=live` is now capped at 100 calls a day per project. Push exists only server to server
  (WebSub), documented for uploads and title or description changes, not for "went live".
- **Rumble** has no route for anyone except the creator: their personal Live Stream API address,
  which contains their live stream key, says `"is_live": true` while they stream. Any other
  automated access to Rumble needs Rumble's prior written permission. So for Rumble, the streamer's
  own app (or the streamer saying so) is the only lawful automatic source.
- **Scraping the public channel page is forbidden by all three** (Twitch's Terms, YouTube's
  Developer Policies, Rumble's Terms).
- **Embedding the live stream is allowed by Twitch and YouTube** through their own players, unobscured,
  adverts intact, at a minimum size, and **encouraged by Rumble for creators' own sites** (third-party
  embedding is not addressed in its terms). Each has a desktop-app wrinkle: Twitch's written rule asks
  for SSL on the embedding domain while the project's own measurement shows `localhost` accepted;
  YouTube asks a desktop app to identify itself with a `Referer` of `https://<app id>` and to prefer an
  OS-provided web view "when available"; Rumble's embed id is found through an endpoint its
  `robots.txt` keeps automated agents out of.

### Twitch

| | |
|---|---|
| Live-status route | Helix `GET /helix/streams?user_login=...` (or `user_id`), up to 100 per request; an empty result means not live (TW-1) |
| Credential | App access token (client credentials: needs the client secret) OR a user access token (TW-2, TW-3) |
| Public open-source desktop app alone? | **Yes, for a viewer or streamer who signs in to Twitch** (Public client, device code or PKCE, no secret); **no** for someone without a Twitch account (TW-3) |
| Push | EventSub `stream.online` / `stream.offline`, "No authorization required". Webhook: app token, HTTPS on port 443 (a server). WebSocket: USER token, 3 connections, 300 subscriptions each, total cost 10 per user token (TW-5 to TW-7) |
| Limits | Token bucket per client ID (and per client ID per user for user tokens); 1 point per call by default; the documented example bucket is 800 a minute (TW-4) |
| Terms | Showing status from the API is ordinary use; cache at most 24 hours; no re-syndication of API data; keys kept secret (Client IDs are public); no scraping (TW-8 to TW-12) |
| Embedding | `player.twitch.tv/?channel=<login>&parent=<domain>`; parent required; SSL required in writing; at least 400 x 300; Twitch's own player only, never obscured, adverts intact (TW-13 to TW-15) |

### YouTube

| | |
|---|---|
| Live-status route | `search.list?channelId=...&type=video&eventType=live` (100 calls a day per project), or the cheaper path: `channels.list` / `playlistItems.list` to find recent videos, then `videos.list` (1 unit) reading `snippet.liveBroadcastContent` = `live` and `liveStreamingDetails`; `liveBroadcasts.list` only for the channel owner, with OAuth (YT-1 to YT-4) |
| Credential | API key for public data; OAuth for the owner's own broadcasts. Both are "API Credentials" that must not be embedded in open source (YT-5, YT-6) |
| Public open-source desktop app alone? | **No, as written.** A server holding a private key can; whether each person may bring their own key is open (YT-6, unknown 4) |
| Push | WebSub (PubSubHubbub), server to server, documented for "uploads a video", title and description changes; nothing documented for going live. The usual RSS address is disallowed by YouTube's `robots.txt` (YT-7, YT-8) |
| Limits | 10,000 units a day for most calls; `search.list` its own bucket of 100 calls a day since 1 June 2026; reset at midnight Pacific (YT-1) |
| Terms | Store non-authorized data at most 30 days, keep it current, show YouTube as the source; no scraping (YT-9 to YT-11) |
| Embedding | IFrame player needs no authorization; a desktop app must identify itself by `Referer`; at least 200 x 200; no overlays; one autoplaying player per page or screen; adverts intact (YT-12 to YT-15) |

### Rumble

| | |
|---|---|
| Live-status route | Only the creator's own Live Stream API address: `livestreams[].is_live`, populated only during a live stream (RU-1) |
| Credential | The address itself, which "includes your user UI as well as your live stream key"; no sign-in (RU-1) |
| Public open-source desktop app alone? | **Only in the creator's own app, about the creator's own channel.** Nothing lets a viewer's app or a server learn another creator's status (RU-1, RU-2) |
| Push | None found; the address is polled (RU-1) |
| Limits | None published; at most 50 recent chat items (RU-1) |
| Terms | Automated access needs "prior written permission"; Rumble's own article invites creators to use the Live Stream API "however you want" (RU-2, RU-3) |
| Embedding | `rumble.com/embed/<embed id>`; encouraged on creators' own websites; third-party embedding not addressed; the embed id comes from an oEmbed endpoint under `/api/`, which `robots.txt` disallows (RU-4, RU-5) |

## How this was researched

Primary sources only: each platform's developer documentation, developer agreement, terms of
service, brand guidelines and help articles, plus the W3C WebSub specification. Before reading any
page of a site, that site's `/robots.txt` was read first (recorded under "robots.txt, as read on
29 November 2026"). Pages were downloaded whole with `curl` and their text compared with each
quotation, so quotations are exact except that line breaks inside a sentence are shown as spaces.
Quotations are kept short; the rest is described in plain words with the page linked.

Twitch's developer pages show no dates of their own. Where a Twitch change matters, the date comes
from Twitch's own changelog (https://dev.twitch.tv/docs/change-log/), marked "(changelog ...)".

## robots.txt, as read on 29 November 2026

- **dev.twitch.tv**: `Allow: /`; disallows only `/user/*`, `/admin/*`, `/login`. The docs were read.
- **www.twitch.tv**: for `User-agent: *` disallows, among others, `/embed/`, `/popout/`, `/chat/`,
  `/stream`, `/search`, `/user/*`; channel pages (`/<name>`) are not listed. Besides `robots.txt`, the
  only address fetched there was `/p/legal/developer-agreement/` (not disallowed), which served the
  same agreement as legal.twitch.com.
- **player.twitch.tv** and **embed.twitch.tv**: `User-agent: *` then `Disallow: /` (only Amazon's
  crawlers are let in). Neither was fetched; what the embed's headers say comes from the project's own
  measurement in `embedded-browser.md`.
- **legal.twitch.com**: no `robots.txt` (404), so no rules; the agreements were read there.
- **help.twitch.tv**: allow all.
- **developers.google.com**: disallows only `/*?*authuser=` and `/youtube/partner/`. Read.
- **www.youtube.com**: for `User-agent: *` disallows `/api/`, `/feeds/videos.xml`, `/live_chat`,
  `/results`, `/t/terms`, `/youtubei/` and others; channel pages (`/@name/live`) are not listed.
  Nothing on www.youtube.com was read except `robots.txt`; YouTube's own Terms of Service live at the
  disallowed `/t/terms` and were not read.
- **rumble.com**: for `User-agent: *` disallows `/l/`, `/api/` and `/premium/` (except the bare page).
  `/s/terms` was read.
- **rumble.support**: `Allow: /`, `Crawl-delay: 5`. Two articles were read, minutes apart.
- **www.w3.org**: `/TR/` allowed. Read.
- **player.rumble.com**: `robots.txt` answered HTTP 421 (misdirected request), so it could not be
  read and nothing on that host was fetched.

---

## Findings: Twitch

- **TW-1. `Get Streams` tells which of up to 100 channels are live, in one request.**
  https://dev.twitch.tv/docs/api/reference/streams (no date shown): `GET https://api.twitch.tv/helix/streams`;
  `user_login` "Returns only the streams of those users that are broadcasting. You may specify a
  maximum of 100 login names." The response gives title, category, `viewer_count`, `started_at` and a
  thumbnail; a channel that is not live is simply absent. One caveat on the same page: "Streams that
  Twitch restricts from discovery aren't included, except the user's own stream if you use a user
  access token".
- **TW-2. `Get Streams` takes either kind of token; app tokens come only from the client credentials
  flow, which needs the client secret and is for servers.** Same page, Authorization: "Requires one
  of the following: A user access token. An app access token."
  https://dev.twitch.tv/docs/authentication/getting-tokens-oauth/ (no date shown): "The Client
  Credentials Grant Flow is meant only for server-to-server API requests that use an app access
  token." Its request carries `client_secret`, described as "Your app’s registered client secret."
- **TW-3. A public client (no secret) is allowed, and is the recommended type on Windows, but it can
  only get user tokens.** Same page, Device Code Grant Flow: public clients "Do not need to maintain a
  client secret." and "Can only get OAuth tokens through the Device Code Grant Flow or the
  PKCE-enhanced Authorization Code Grant Flow. They can’t use the other flows, such as the Client
  Credentials Grant Flow"; "if your application is on a more open platform (such as windows) we
  suggest using public." The PKCE flow "is meant for apps that don’t use a server or otherwise can’t
  securely store a Client Secret, such as client-side JavaScript apps, mobile apps, and desktop apps."
  Dates: Device Code Flow "is now generally available" (changelog 2023-12-05); "Added support for
  PKCE-enhanced Authorization Code Grant Flow." (changelog 2026-11-25). Access tokens from the device
  flow last 4 hours; its refresh tokens are one-use and expire after 30 days unused (same page).
  https://dev.twitch.tv/docs/authentication/ (no date shown): third-party apps that keep an OAuth
  session "must call the /validate endpoint to verify that the access token is still valid."
- **TW-4. Rate limits are a points bucket per client ID; user-token calls get their own bucket per
  user.** https://dev.twitch.tv/docs/api/guide/ (no date shown): "the default points value per request
  for an endpoint is 1"; "If your bucket runs out of points within 1 minute, the request returns status
  code 429."; "For requests that specify a user access token, the limits are applied per client ID per
  user per minute." The only number on the page is an example header, "Ratelimit-Limit: 800"; the page
  tells apps to read the live `Ratelimit-*` headers instead.
- **TW-5. Push: `stream.online` and `stream.offline` need no authorization from the broadcaster.**
  https://dev.twitch.tv/docs/eventsub/reference/stream (no date shown; the old
  `eventsub-subscription-types` address redirects here): "The stream.online subscription type sends a
  notification when the specified broadcaster starts a stream." Authorization: "No authorization
  required." The same for `stream.offline`.
- **TW-6. Webhooks need an app token and a public HTTPS server; WebSockets need a USER token.**
  https://dev.twitch.tv/docs/eventsub/handling-webhook-events/ (no date shown): "Your callback must use
  SSL and listen on port 443." https://dev.twitch.tv/docs/eventsub/handling-websocket-events/ (no date
  shown): "When subscribing to events, webhooks uses app access tokens and WebSockets uses user access
  tokens. If you use app access tokens with WebSockets, the subscriptions will fail." A WebSocket must
  subscribe within 10 seconds of the welcome message or it is closed, and lost events are not replayed.
- **TW-7. Subscription limits and costs.** https://dev.twitch.tv/docs/eventsub/manage-subscriptions/
  (no date shown): "There is a limit of 3 subscriptions with the same type and condition values."
  `stream.online` costs 1 when the broadcaster has not authorized the app: "However, there is no cost
  if that user has authorized your application (i.e., you have an OAuth scope for that user)." WebSocket
  limits "apply per user token (client ID and user ID tuple)": "You may create a maximum of 3 WebSockets
  connections with enabled subscriptions.", each with "a maximum of 300 enabled subscriptions", and "The
  max_total_cost is 10 across all subscriptions." For webhooks the page's examples show
  `"max_total_cost": 10000`, which "grows as users authorize your application". So a viewer's app
  watching by WebSocket can follow at most 10 channels whose owners have not authorized the same app;
  a streamer subscribing to their own channel pays nothing.
- **TW-8. Client IDs are public; secrets are never exposed, "even in an obscured form".**
  https://dev.twitch.tv/docs/authentication/register-app/ (no date shown): "Client IDs are considered
  public and can be embedded in a web page’s source." and, of client secrets, "You must keep it
  confidential and never expose it to users, even in an obscured form." Also: "Do not share client IDs
  among applications; each application must have its own client ID." Registering an app needs a
  Twitch account with two-factor authentication.
- **TW-9. The Developer Services Agreement: keys secret, rate limits respected.**
  https://legal.twitch.com/legal/developer-agreement/ ("Last modified on 12/04/2024"), IV.B Keys: "All
  activities that occur using your Keys are your responsibility. Keep them secret." IV.C forbids
  attempts to "exceed or circumvent any limitations on the API calls you may make". The agreement has
  no clause about open-source projects as such; II.B.3 forbids using the Program Materials with
  software under licences "(e.g., open source software licenses) that, when combined with the Program
  Materials, would require Twitch to disclose" them, which is about copyleft code mixed with Twitch's
  own code, not about calling the API.
- **TW-10. Storage: 24 hours, keep it current, no re-syndication.** Same agreement, Schedule 1, C:
  do not store Twitch Content or Program Materials unless you "cache such information for only a
  twenty-four hour time period without further sharing it with third parties."; "Re-syndication and
  re-distribution of Program Materials or data as available from a Twitch API is prohibited."; cached
  results must be updated to "honor changes". Schedule 1 says it covers Twitch's "application
  programming interfaces, embeddable players, and other materials".
- **TW-11. Naming Twitch is fine; implying affiliation is not.** https://legal.twitch.com/legal/trademark/
  ("Last modified on 07/11/2018"): "Do use Twitch Brand Assets to refer to Twitch, our services and
  websites, our apps and anything else we offer." and "Don’t use Twitch Brand Assets in a way that
  suggests an affiliation, partnership, sponsorship or endorsement by or with Twitch." The agreement
  (II.B.2.ii) licenses the marks "solely to attribute Twitch’s offerings as the source".
- **TW-12. Scraping twitch.tv is forbidden (a negative finding).** https://legal.twitch.com/legal/terms-of-service/
  ("Last modified on 08/12/2026"), section 7 License: the licence does not permit "(d) use of any data
  mining, robots, or similar data gathering or extraction methods". Section 10 Prohibited Conduct, xi:
  no access "by means of any robot, spider, scraper, crawler, or other automated means for any purpose".
  So reading `twitch.tv/<name>` to see whether someone is live is out, whatever `robots.txt` says about
  channel pages.
- **TW-13. Embedding: a required `parent`, SSL, a minimum size, never obscured.**
  https://dev.twitch.tv/docs/embed/ (no date shown), Embedded Experiences Requirements: "1.1 Domains
  that use Twitch embeds must use SSL certificates."; 1.2 the `parent` parameter verifies where the
  embed is used, and without it viewers get an error sending them to Twitch; "1.3 Embeds must utilize
  only Twitch-approved player elements and should not be obscured in any way by other page elements".
  https://dev.twitch.tv/docs/embed/video-and-clips/ (no date shown): "Embedded video windows must be at
  least 400x300 pixels."; `parent` is "Required. Domain(s) that will be embedding Twitch."; the iframe is
  `https://player.twitch.tv/?channel=<login>&parent=<domain>`. Dates: `parent` added (changelog
  2020-03-18); minimum sizes standardized (changelog 2025-08-14).
- **TW-14. The embed itself reports when a channel goes live.** Same page, events of the interactive
  player: `Twitch.Player.ONLINE` "Loaded channel goes online." and `Twitch.Player.OFFLINE` "Loaded
  channel goes offline." The embed takes no token, so this needs no credentials, but it works only for
  a player that is actually loaded.
- **TW-15. The agreement's embedding rules: Twitch's player only, adverts untouched.** Developer
  agreement, Schedule 1, D.1: "You must adopt and integrate our embeddable player for all Twitch video
  content."; "Do not modify, replace, interfere with, limit, block, cover, or obscure: (a) the
  functionality of embeddable experiences, including advertisements within the player"; Twitch "may
  disable autoplay when the embed is not relevant or related to the user experience, meaning the embed
  is hidden, obscured" or placed mainly "to inflate viewer count". Embeds must not be used on sites that
  "attempt to replicate the Twitch experience without offering additional content or data of
  substantial value on the same page".
- **TW-16. `localhost` as the parent: the documents and the project's measurement disagree.** The
  written rule is TW-13's 1.1 (SSL). The project's own spike (`embedded-browser.md`, section "Platform
  embeds") recorded the player's header as `frame-ancestors http://localhost:* https://localhost:*`
  for `parent=localhost` and the embed accepted from `http://localhost:8788`. No Twitch page read today
  mentions `localhost`. That measurement is the project's, not a Twitch statement, and was not
  repeated today because `player.twitch.tv`'s `robots.txt` disallows all agents. See unknown 2.

## Findings: YouTube

- **YT-1. Quota: 10,000 units a day, and search has had its own bucket of 100 calls a day since 1 June
  2026.** https://developers.google.com/youtube/v3/determine_quota_cost (Last updated 2026-11-12):
  "Projects that enable the YouTube Data API have a default quota allocation of 100 search.list calls,
  100 videos.insert calls, and 10,000 units per day combined for all other endpoints." and "Daily quotas
  reset at midnight Pacific Time (PT)." Table: `videos.list` 1, `channels.list` 1, `playlistItems.list`
  1, `liveBroadcasts.list` 1. https://developers.google.com/youtube/v3/revision_history (entry "June 1,
  2026"): "API calls to the videos.insert and search.list methods will be charged to their own respective
  quota buckets." Before that, the same history (entry "November 11, 2014") says "The quota cost for a
  call to the search.list method has changed to 100 units.", which is the figure in the question as
  asked; that entry already pointed to the cheaper path of `channels.list` and then `playlistItems.list`
  for a channel's uploads (YT-3).
- **YT-2. `search.list` can ask for a channel's live videos.**
  https://developers.google.com/youtube/v3/docs/search/list (Last updated 2026-11-12): "Quota impact: 100
  calls per day. A call to this method has a quota cost of 1 unit in the Search Queries quota bucket."
  `eventType` "restricts a search to broadcast events" and needs `type=video`; its value "live – Only
  include active broadcasts." With `channelId` set it limits results to that channel. At 100 calls a day
  per project, one channel can be searched about every 15 minutes, and no more.
- **YT-3. `videos.list` says whether a known video is live, for 1 unit.**
  https://developers.google.com/youtube/v3/docs/videos (Last updated 2026-11-23):
  `snippet.liveBroadcastContent` "Indicates if the video is an upcoming/active live broadcast. Its value
  is none if the video is not an upcoming/active live broadcast." (values `live`, `none`, `upcoming`).
  `liveStreamingDetails` is present for "an upcoming, live, or completed live broadcast"; its
  `actualEndTime` "will not be available until the broadcast is over". https://developers.google.com/youtube/v3/docs/videos/list
  (Last updated 2026-11-12): "Quota impact: A call to this method has a quota cost of 1 unit." The `id`
  parameter takes a comma-separated list. To find candidate videos cheaply:
  https://developers.google.com/youtube/v3/docs/channels/list (Last updated 2026-11-12): `forHandle`
  "specifies a YouTube handle, thereby requesting the channel associated with that handle", 1 unit; the
  channel's `contentDetails.relatedPlaylists.uploads` is "The ID of the playlist that contains the
  channel's uploaded videos." (https://developers.google.com/youtube/v3/docs/channels, Last updated
  2026-11-16), read with `playlistItems.list` at 1 unit. Whether a live broadcast appears in that
  playlist while live is not stated (unknown 3).
- **YT-4. `liveBroadcasts.list` is only for the channel owner, signed in.**
  https://developers.google.com/youtube/v3/live/docs/liveBroadcasts/list (Last updated 2026-11-12): "This
  request requires authorization with at least one of the following scopes." (`youtube.readonly` and
  others); `mine` "Set the parameter value to true to only retrieve your own broadcasts.";
  `broadcastStatus=active` "Return current live broadcasts."
- **YT-5. An API key is enough for public data; OAuth is for a person's own data.**
  https://developers.google.com/youtube/registering_an_application (Last updated 2026-11-12): "Use an
  API key for requests that only retrieve public data, such as public video metadata or search
  results." OAuth is required for writes and "requests that retrieve private user data".
- **YT-6. No API credentials in open source, one project per client.**
  https://developers.google.com/youtube/terms/developer-policies (Last updated 2026-11-06), III.D
  (API Credentials): you must not share credentials with third parties "or embed your API Credentials in
  open source projects."; "you must create exactly one (1) API Project for that API Client"; "You must
  only use API Credentials assigned to you and to your API Project". The definition (IV): "API
  Credentials" means "the credentials assigned by YouTube or Google through the Google Developer Console
  that each API Project authenticates with", which as written reads on an API key and an OAuth client
  alike. The
  6 November finding (YT-8) left open whether credentials shipped only inside the built program, not in
  the repository, satisfy this; nothing read today settles it.
- **YT-7. Push is server to server, and is documented for uploads and edits, not for going live.**
  https://developers.google.com/youtube/v3/guides/push_notifications (Last updated 2026-11-12): push uses
  PubSubHubbub, "a server-to-server publish-subscribe protocol for Web-accessible resources"; a callback
  server is notified when a channel "uploads a video", "updates a video's title" or "updates a video's
  description". The topic is `https://www.youtube.com/xml/feeds/videos.xml?channel_id=CHANNEL_ID` and the
  hub `https://pubsubhubbub.appspot.com`. https://www.w3.org/TR/websub/ ("W3C Recommendation 02 June
  2026"): a subscriber "must be directly network-accessible and is identified by its Subscriber Callback
  URL." So a desktop app behind a home router cannot subscribe; a relay with a public HTTPS address can.
  Whether a stream going live triggers a notification is not documented (unknown 3).
- **YT-8. The well-known public RSS feed is disallowed to automated agents (a negative finding).**
  www.youtube.com's `robots.txt` (no date shown) lists `Disallow: /feeds/videos.xml` for `User-agent: *`
  (only Google's own advertising crawler is exempt), and the developer documentation read today does
  not document that address (only the hub topic in YT-7). With YT-11's ban on scraping, polling
  `https://www.youtube.com/feeds/videos.xml?channel_id=...` is not an available route, and the feed was
  not fetched to see whether it lists live streams.
- **YT-9. Storage: at most 30 days, kept current.** Developer Policies, III.E.4: "API Clients may
  temporarily store limited amounts of Non-Authorized Data for as long as is necessary for the purposes
  of the API Client but not longer than 30 calendar days."; "API Clients should reflect metadata changes
  and viewcount updates as quickly as possible." A live flag goes stale in minutes, so the 30-day ceiling
  is not the binding limit here; freshness is.
- **YT-10. Show YouTube as the source; logos link back.** Developer Policies, III.F (Branding): any
  feature that displays YouTube content, channels included, "must make clear to the viewer that YouTube
  is the source of the relevant content by displaying YouTube Brand Features". 
  https://developers.google.com/youtube/terms/branding-guidelines (Last updated 2025-08-20): "any YouTube
  logo used within an application must link back to YouTube content or to a YouTube component of that
  application", and the YouTube name must never be used "in conjunction with the overall name of your
  application".
- **YT-11. Scraping is forbidden (a negative finding).** Developer Policies, III.E (Scraping): you
  "must not, and must not encourage, enable, or require others to, directly or indirectly, scrape
  YouTube Applications or Google Applications". Only public search engines may scrape, and only within
  `robots.txt`. So reading `youtube.com/@name/live` to see whether someone is live is out for any app
  that uses YouTube's API services; YouTube's own Terms of Service could not be read (`robots.txt`).
- **YT-12. The embedded player needs no authorization.** Developer Policies, III.D: "The YouTube IFrame
  Player API service, which lets you embed videos in a website, does not require authorization". A live
  broadcast is embedded by its video id (`https://www.youtube.com/embed/VIDEO_ID`); no per-channel live
  embed address is documented on https://developers.google.com/youtube/player_parameters (Last updated
  2026-11-01), so the app needs the live video's id (YT-3).
- **YT-13. A desktop app must identify itself through `Referer`, in a set format.**
  https://developers.google.com/youtube/terms/required-minimum-functionality (Last updated 2026-11-06):
  players "must provide identification through the HTTP Referer request header."; "In WebView
  integrations such as a mobile app or desktop app, HTTP Referer is empty by default"; for a desktop app
  "set the Referer by adding it as an HTTP Header"; format: "Specify HTTPS as the protocol. Within the
  URL, the domain name must be your application identifier ("app ID")"; "If the app is not hosted on a
  store, use the app ID that is registered with the operating system during app install". The same
  page: "use one of the OS-provided WebView types when available", with examples for Android and Apple
  systems only.
- **YT-14. Size, overlays and autoplay.** Same page: "Embedded players must have a viewport that is at
  least 200px by 200px."; "We recommend 16:9 players be at least 480 pixels wide and 270 pixels tall.";
  "You must not display overlays, frames, or other visual elements in front of any part of a YouTube
  embedded player, including player controls."; "A page or screen must not have more than one YouTube
  player that automatically plays content simultaneously."; autoplay may not start until "more than half
  of the player is visible on the page or screen".
- **YT-15. Adverts and the player stay untouched.** Developer Policies, III.I: you must not "modify,
  interfere with, replace, or block advertisements placed or served by YouTube" nor "modify, build upon,
  or block any portion or functionality of a YouTube player".

## Findings: Rumble

- **RU-1. The creator's Live Stream API says whether they are live, and its address holds their stream
  key.** https://rumble.support/en/help/how-to-use-rumble-s-live-stream-api ("Last updated on 20 Nov,
  2025"): the example response carries a `livestreams` array with `"is_live": true`, the title,
  `watching_now`, likes and chat; "All of the values under "livestreams" including chat messages and
  rants are only populated during a live stream."; "The API URL includes your user UI as well as your
  live stream key. Authentication is not required for this version of the API."; "Only share these URLs
  with trusted third parties. You can reset the URL and revoke access at any time." The address is
  created at `https://rumble.com/account/livestream-api` (behind sign-in). The example output even
  includes a `stream_key` field. No push, no rate limit and no other channel's data are described.
- **RU-2. Every other automated access needs written permission (a negative finding).**
  https://rumble.com/s/terms ("Last modified September 1, 2026"), RESTRICTIONS ON AUTOMATED SOFTWARE:
  "You are prohibited from employing any form of automated software to interact with or access the
  Rumble Site, including but not limited to programming scripts, bots, or any other automated means,
  without the prior written permission of Rumble." Also: "Systematic retrieval of data or Content from
  the Rumble Service to create or compile, directly or indirectly, a collection, compilation, library,
  database or directory without prior written permission from Rumble is prohibited." Scraping a Rumble
  channel page for a live badge falls under both.
- **RU-3. Rumble's own article invites creators to use the Live Stream API freely.** Same article as
  RU-1: "For now, you have full reign on using and implementing the Rumble Live Stream API however you
  want!" It sits beside the Terms' written-permission rule; see "Where sources disagree".
- **RU-4. Embedding is encouraged for creators' own sites; third-party embedding is not addressed.**
  https://rumble.support/help/rumble-basics-how-to-embed-your-video ("Last updated on 16 Dec, 2022"):
  "Let's see how simple it is to share your videos and Rumble video player right to your website." (the
  steps are in a video, not text). The Terms mention a "Rumble Monetized Embed Code" for its publisher
  programme and grant a licence to "use the Rumble Player on any single computer", but say nothing about
  a third party embedding someone else's video, live or not. The Rumble name: "You will not display or
  use the Rumble Marks, in any manner that would constitute infringement of Rumble's rights, without
  Rumble's prior permission."
- **RU-5. The embed id needs an endpoint `robots.txt` keeps agents out of.** The project's spike
  (`embedded-browser.md`) found that Rumble's embed endpoint sends no `frame-ancestors` or
  `X-Frame-Options`, so it embeds from anywhere, but that "its embed id is **not** the id in a video
  page's URL" and is found through `https://rumble.com/api/Media/oembed.json?url=<page url>`. rumble.com's
  `robots.txt` disallows `/api/` for all agents, and RU-2 needs written permission for automated access,
  so an app that looks the id up by itself is outside both; a person pasting the embed code from
  Rumble's own Share > Embed button is not.
- **RU-6. A "Platform API" exists but could not be read.** A search result pointed to
  `https://player.rumble.com/developers/Rumble-Platform-API.html` and a methods page; the host answered
  HTTP 421 to both `robots.txt` and the pages, as it did on 6 November (RU-1 of that finding). What it
  returns, whether it reports live status, and on what terms, is unknown.

## What changed since the 6 November finding

- **Twitch was not covered then.** Everything under TW-* is new.
- **YouTube search moved to its own bucket** of 100 calls a day (1 June 2026, YT-1). The 6 November
  finding quoted the upload method's matching 100-a-day bucket (its YT-1) but not search's.
- **YouTube push**: that finding (YT-10) said push "is a server-to-server hub for new uploads only".
  Today's page also lists title and description changes; the point stands that going live is not
  listed.
- **Rumble's Live Stream API (its RU-2)**: today's reading adds that the address contains the creator's
  live stream key and that the response carries `is_live`. Its "read-only address with no sign-in"
  stands. The Platform API is still unreachable (421).

## Where sources disagree

1. **Twitch and `localhost`.** Twitch's written requirement 1.1 says embedding domains "must use SSL
   certificates" (TW-13); the project's own measurement found the player's header admitting
   `http://localhost:*` and the embed accepted from plain HTTP on localhost (TW-16). The written rule is
   the more authoritative statement of what Twitch permits; the measurement only shows what the player
   tolerates today. A judgement: build to `https://localhost` if it can be done cleanly, or ask Twitch
   (unknown 2).
2. **Rumble's Terms against Rumble's help article.** The Terms (1 September 2026) forbid any automated
   access "without the prior written permission of Rumble" (RU-2); Rumble's own article (20 November
   2025) publishes the Live Stream API for creators to wire into their tools "however you want" (RU-3).
   A judgement: a published Rumble article written for this purpose is reasonably read as Rumble's
   written permission for a creator's own tool to read that creator's own address, and for nothing more.
3. **YouTube's `Referer` rule and the project's localhost page.** The spike made YouTube play by serving
   the watch page from `http://localhost` so the browser sends a `localhost` referrer
   (`embedded-browser.md`); the Required Minimum Functionality page asks a desktop app to send
   `https://<app id>` (YT-13). The first was measured to work; the second is what the written rule
   asks for and was not tested.

## What is still unknown, and what would settle it

1. **Does Twitch's "limit of 3 subscriptions with the same type and condition values" count per client
   ID across all users, or per user token?** If per client ID, at most three viewers' apps could follow
   one streamer by WebSocket. **Settles it:** a test with a throwaway Public app and four test Twitch
   accounts subscribing to the same channel's `stream.online` (free, about an hour), or a question on
   Twitch's developer forum.
2. **Will Twitch accept `parent=localhost` from a desktop app in writing, over plain HTTP?** **Settles
   it:** asking through Twitch's embed feedback form (https://link.twitch.tv/embed-feedbackform, linked
   from the embed page) or developer support (free, days to weeks); or serving the watch page on
   `https://localhost` and re-running the spike (an afternoon).
3. **Does YouTube's push fire when a stream goes live, and do live broadcasts appear in the uploads
   playlist while live?** **Settles it:** subscribing a test callback on the VPS to a channel that
   streams on a schedule, plus one `playlistItems.list` call during the stream (free, one day, a few
   units).
4. **May each person bring their own YouTube API key, and does a key shipped only in the built program,
   not the repository, count as embedding "your API Credentials in open source projects"?** (The
   6 November finding's unknown 3.)
   **Settles it:** a written answer from YouTube API Services compliance, asked through the quota
   extension or audit form (free, weeks).
5. **Does "use one of the OS-provided WebView types when available" rule out a bundled Chromium (CEF)
   on Windows, where WebView2 exists?** **Settles it:** a question to YouTube API support (free); the
   fallback is WebView2 for the YouTube case on Windows, which the browser-engines research
   (`docs/reference/research/2026-11-21-browser-engines/`) already covers.
6. **Rumble: may third-party apps embed Rumble videos and live streams, may an app look up embed ids
   through the oEmbed endpoint, and does the Platform API report live status?** **Settles it:** writing
   to Rumble for permission, naming the use (free, weeks; the reply is the "prior written permission"
   the Terms require). Reading the Platform API pages needs that host to answer; a browser by hand might.
7. **Would a relay passing its `Get Streams` results (who is live on Twitch) to other relays be "re-syndication" under
   Schedule 1, C?** **Settles it:** a question to Twitch developer support (free). The design below
   avoids the question by having the streamer publish their own status.
8. **What does Twitch mean by streams it "restricts from discovery"?** **Settles it:** Twitch developer
   support, or noticing a stream missing from `Get Streams` while live (free).

## Sources you could not reach

- **https://www.youtube.com/t/terms**: disallowed by www.youtube.com's `robots.txt`. Hoped for: YouTube's
  own scraping and automated-access clause for ordinary users (the API clause, YT-11, was read instead).
- **https://www.youtube.com/feeds/videos.xml?channel_id=...**: disallowed by `robots.txt`. Hoped for:
  whether the feed lists upcoming and live broadcasts.
- **https://player.twitch.tv/** and **https://embed.twitch.tv/**: `Disallow: /` for all agents but
  Amazon's. Hoped for: the embed's current `Content-Security-Policy` for `parent=localhost`; the
  project's earlier measurement was used instead (TW-16).
- **www.twitch.tv channel pages**: not fetched; Twitch's Terms forbid automated access (TW-12).
- **Twitch's "initial announcement" of the `parent` requirement**: named on the embed page with no link
  in its markup.
- **https://player.rumble.com/developers/Rumble-Platform-API.html** and its methods page: HTTP 421, and
  the host's `robots.txt` also answered 421. Hoped for: what the Platform API returns, whether it reports
  live status, how keys are issued and on what terms.
- **https://rumble.com/api/Media/oembed.json**: disallowed by `robots.txt` (`/api/`); not fetched.
- **https://rumble.com/account/livestream-api**: behind sign-in. Hoped for: the address format and any
  terms shown when it is created.
- **The steps of Rumble's embed article**: inside a video, not text.

## What it means for this project

### Certain (from the sources above)

- **A client secret or API credential cannot live in the open-source code.** Twitch: secrets are never
  exposed "even in an obscured form" (TW-8) and keys are kept secret (TW-9); its Client ID may be
  public (TW-8). YouTube: no API credentials "in open source projects", and that covers API keys and
  OAuth clients (YT-6). Rumble's address carries the creator's stream key (RU-1).
- **Twitch can be checked by a desktop app with no secret**, but only with a signed-in Twitch user's
  token (TW-3), and app tokens are for servers (TW-2). A server holding its own secret in its own
  configuration is exactly what the client credentials flow is for (TW-2).
- **YouTube cannot be checked by the open-source app on its own** as the policies are written (YT-6);
  a server with a private key can, and search is capped at 100 calls a day (YT-1, YT-2).
- **Rumble can be checked only by the creator's own tool**, from the creator's own address (RU-1); there
  is no documented route for anyone else, and other automated access needs written permission (RU-2).
- **No scraping of channel pages on any of the three** (TW-12, YT-11, RU-2).
- **Caching limits**: Twitch 24 hours without sharing (TW-10); YouTube 30 days, kept current (YT-9).
- **Embedding uses each platform's own player, unobscured, adverts intact**, at least 400 x 300 for
  Twitch (TW-13, TW-15) and 200 x 200 for YouTube with no overlays and one autoplaying player per page or
  screen (YT-14, YT-15). Twitch requires `parent`; YouTube requires `Referer` identification (YT-13).
- **A person declaring that they are live, with a link to their channel, uses no platform API and reads no platform page**,
  so none of the developer agreements, the automated-access clauses or the caching rules above apply to
  it. What supports that: each of those rules is scoped to API use or automated access (Twitch Schedule
  1 covers "the Twitch APIs", TW-10; YouTube's policies govern "API Clients", YT-6; Rumble's clause is
  about "automated software", RU-2), and Twitch's trademark guidelines invite using its name "to refer to
  Twitch" (TW-11). No page read asks anyone's permission to link to a public channel.

### Judgement calls (the author's opinion; a reader may weigh the same sources differently)

- **Build in three layers, cheapest first.** (1) **Self-declared**: the streamer marks themselves live
  with a link, signed by their own key like any announcement, with an expiry and a heartbeat so a
  forgotten "live" lapses by itself. It works for every platform, today, with no permission. (2) **The
  streamer's own app confirms it**: Twitch, by signing in through a Public client (device code or PKCE)
  and subscribing over EventSub WebSocket to `stream.online` / `stream.offline` for their own channel,
  free because they authorized the app (TW-7); Rumble, by polling their own Live Stream API address on
  their own computer, the address kept in their vault and never sent anywhere (RU-1). The app then
  publishes the signed status itself. (3) **A relay checks** only where it adds something: Twitch, with
  that relay operator's own registered app and secret in the server's configuration (one `Get Streams`
  call covers 100 channels, TW-1), or EventSub webhooks on the relay's public HTTPS address (TW-6);
  YouTube, with the relay's own private API key, WebSub for the trigger and `videos.list` to confirm
  (YT-3, YT-7). Never for Rumble.
- **Prefer the streamer's app or a relay to each viewer's app.** A viewer's app checking Twitch needs
  every viewer to have a Twitch account (TW-3), caps WebSocket push at 10 channels whose owners have not
  authorized the app (TW-7), may hit the three-per-condition limit (unknown 1), and tells Twitch which
  channels that viewer watches. The project's privacy stance favours the streamer publishing their own
  status, which reveals nothing about who is watching.
- **The streamer publishing their own status also sidesteps Twitch's re-syndication clause** (TW-10,
  unknown 7): a person stating their own live state is their claim, not Twitch's API data passed on. A
  relay that federates raw `Get Streams` results to other relays is the riskier reading.
- **Each relay operator registers their own Twitch app** ("each application must have its own client
  ID", TW-8) and their own Google project (YT-6). The shared code carries no credentials; the in-app
  relay settings take them, in line with the GUI-first rule.
- **The Rumble address is a secret on a par with a password**, because it carries the stream key (RU-1).
  The app should store it in the vault, warn when it is pasted anywhere else, and never put it in a
  relay's configuration.
- **Do not use a hidden Twitch player to sense ONLINE events.** TW-14 works only for a loaded player,
  and a hidden one runs into "should not be obscured" (TW-13) and the autoplay and viewer-count clause
  (TW-15). Listening to the player's events is fine when the player is genuinely on screen.
- **On in-game screens**, the embedded browser renders the page offscreen at its own pixel size, so the
  minimum sizes (TW-13, YT-14) apply to that page, not to how far away the screen is; render at least
  480 x 270 for YouTube and 400 x 300 for Twitch whatever the in-world distance. A 3D object passing in
  front of a monitor is not a page element, but YouTube forbids anything "in front of any part" of the
  player and Twitch any obscuring (YT-14, TW-13), so the careful reading pauses or mutes a stream whose
  screen is substantially blocked and lets only one YouTube screen autoplay at a time (YT-14). Adverts
  stay untouched everywhere (TW-15, YT-15).
- **For YouTube, send `Referer: https://<app id>`** as the Required Minimum Functionality page asks of a
  desktop app (YT-13), rather than relying on the localhost page's referrer, and settle the web-view
  question (unknown 5) before the Watch page's external embeds ship.
- **Keep Twitch's embed script out of the AGPL repository.** The iframe address needs no script; if the
  interactive player is used, load Twitch's `v1.js` from Twitch at run time rather than vendoring it,
  which keeps clear of the agreement's clause on copyleft code combined with Twitch's materials (TW-9).
- **For Rumble embeds, let the person paste the embed code** from Rumble's own Share > Embed button,
  rather than the app calling the oEmbed endpoint by itself (RU-5), until Rumble answers unknown 6.
- **Say on screen what is not possible and why**, per the standing rule: YouTube live status shows only
  where a relay has a YouTube key (a PLATFORM HOLDER'S RULE, YT-6); Rumble live status comes only from
  the streamer themselves (a PLATFORM HOLDER'S RULE, RU-2); Twitch video on the in-world screens still
  waits on H.264 (a PATENT limit, per the 2026-09-19 finding).

**I am not a lawyer, and none of this is legal advice.** It is a dated reading of public pages so
that, when the question comes back, a reader can see exactly what was read, when, and in which words.
Before the app checks anyone's live status on anyone else's behalf, someone should re-read TW-10, YT-6
and RU-2 against the platforms' pages on that day.
