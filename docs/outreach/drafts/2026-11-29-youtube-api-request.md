# Letter to YouTube API Services: bring-your-own keys and embedding (draft)

**Status: draft, not sent.** For the operator to send when he chooses. Nothing in it names him: fill
in `[your name]` and `[your email]` before sending.

**Why it exists.** YouTube's policies forbid API keys in open-source code, so HumanityOS can only check
YouTube live status where someone brings their own key, and its embedding rules leave open how a desktop
app with in-game screens should identify itself. The research, with every quotation:
[`docs/reference/findings/2026-11-29-youtube-rumble-contacts.md`](../../reference/findings/2026-11-29-youtube-rumble-contacts.md)
(where to ask) and
[`docs/reference/findings/2026-11-29-stream-live-status.md`](../../reference/findings/2026-11-29-stream-live-status.md)
(the rules the questions are about). The plan: [`docs/design/stream-live-status.md`](../../design/stream-live-status.md),
decision 2.

## Where it goes, and what sending it commits to

YouTube has no email address for policy questions. Its guide sends anyone unsure whether a service is
allowed to the **YouTube API Services - Audit and Quota Extension Form**:
https://support.google.com/youtube/contact/yt_api_form

Before the form can be sent, it needs:

1. **A Google Cloud project with the YouTube Data API turned on** (free, at
   https://console.cloud.google.com/), because the form asks for its project number. Turning the API on
   accepts the YouTube API Services Terms of Service.
2. **A tick that says "I have read and agree to the Terms of Service"**, and consent to Google reading the
   form with automated and AI systems.
3. **Your legal name and a contact address.** YouTube may name a person who applies as an individual.

So sending this means accepting YouTube's API terms as an individual: the same terms any later server
key would accept, brought forward.

**How to fill in the form:**

| Field | Answer |
|---|---|
| Select the reason for your request | Complete a compliance audit to request for additional quota (the only fitting choice; quota stays default below) |
| Are you applying | As an individual user |
| Your Organization's Legal Name | self |
| Your Organization's Primary Website | https://united-humanity.us |
| Category | Social Media and Community Platforms |
| Organization Size / Type | Other (please specify): volunteer open-source project, no company |
| Describe your organization's work as it relates to YouTube | **the text in the first box below** (it fits the 5,000-character limit) |
| Who is your target audience? | **the text in the second box below** |
| API Client Name | HumanityOS (the name does not contain "YouTube") |
| Primary Access URL | https://united-humanity.us |
| Privacy Policy URL | https://united-humanity.us/privacy |
| Is your API Client publicly accessible? | Yes |
| Demo account | none needed to look around; if the form insists, link a short screen recording of the profile's "I'm live" and a Watch button |
| Google Cloud Project Number | the number from step 1 |
| Use Case Category | Websites & Mobile Apps; Others: "live status of a server's own members" |
| Does this API Client require users to sign in with their Google Account? | No |
| Total quota | No change / Default quota (10k quota points) |

## The text to paste

Paste into "Describe your organization's work as it relates to YouTube":

```text
Hello YouTube API Services team,

I am writing about HumanityOS, a free, open-source cooperative platform: website https://united-humanity.us, source code https://github.com/Shaostoul/Humanity (AGPL-3.0). It is a volunteer project with no company or nonprofit behind it, so I am applying as an individual. HumanityOS is a desktop and web app with chat, profiles and a shared 3D world. We are not asking for more quota. Your guide "Complying with YouTube's Developer Policies" says to apply through this form when unsure whether a service is allowed, so these are questions before we build anything.

What we want to do:
1. People who stream on YouTube can already mark "I'm live" on their HumanityOS profile, with a link to watch on YouTube. They do this by hand; no YouTube API is used.
2. Later, a HumanityOS server could check whether its own members' channels are live, using videos.list and the channel's uploads playlist, and search.list only within its daily limit.
3. People could watch a live stream inside the app, including on a screen in the 3D world, in YouTube's own embedded player with its controls and advertising untouched.

What we will not do: no scraping of YouTube pages or feeds; no downloading, storing or re-hosting of video; no covering, changing or blocking of the player or its ads; no tracking of which person watches which channel (a viewer's app contacts YouTube only when that person presses Watch); and no API key or OAuth client in our source code or in our downloads.

Our questions:
1. Bring your own key. Because our code is open source, your Developer Policies (section III.D) rule out shipping a key of our own. May each person who runs a HumanityOS server create their own Google Cloud project and API key and enter it in that server's settings, so the server checks live status only for its own members? May an individual do the same in their own copy of the desktop app, for their own channel only?
2. If so, would many independent operators, each with one project of their own running the same open-source software, count as separate API Clients that each have exactly one project, or as the sharding your guide forbids? Is each operator then responsible for their own audit, quota and privacy policy, rather than the HumanityOS project?
3. Identifying a desktop app. Your Required Minimum Functionality page asks a desktop app to send a Referer of https:// followed by its app ID. Our Android app's ID is us.united_humanity.humanityos; our Windows and Linux builds are downloaded from our website and GitHub, not from a store. May those builds send https://us.united_humanity.humanityos?
4. Which web view. The same page asks for an OS-provided WebView when available. On Windows and Linux we would prefer an open-source embedded Chromium (CEF), installed only if the person chooses it. Is that acceptable, or should we use Microsoft WebView2 on Windows?
5. Screens in a 3D world. The player page would be drawn at its own full size (at least 480 x 270 pixels) and shown on a screen inside the 3D scene, so its controls and ads stay intact, but it may be seen from a distance or at an angle, and something in the world could briefly pass between the viewer and the screen. We plan to pause a player whose screen is mostly out of view, and to let only one YouTube player play automatically at a time. Does this meet your rules on overlays and autoplay?

Thank you. A written answer, even a short one, would let us build this correctly from the start.

[your name]
[your email]
```

Paste into "Who is your target audience?":

```text
Anyone who uses HumanityOS, a free, open-source platform for chat, profiles and a shared 3D world, at any age the platform allows; in particular people who stream on YouTube and want their community to know when they are live, and the people who want to watch them.
```

## After sending

- Keep the reply. A written answer settles the stream finding's unknowns 4 (bring-your-own keys) and 5
  (which web view); it belongs in a new dated finding that quotes it.
- Until an answer comes, YouTube stays self-declared in the app ("I'm live" by hand), and no server holds
  a YouTube key.
