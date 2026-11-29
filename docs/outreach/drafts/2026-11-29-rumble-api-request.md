# Letter to Rumble: embedding, oEmbed, live status and the Platform API (draft)

**Status: draft, not sent.** For the operator to send when he chooses. Nothing in it names him: fill
in `[your name]` and `[your email]` before sending.

**Why it exists.** Rumble's Terms forbid any automated access "without the prior written permission of
Rumble", and say nothing about other apps embedding Rumble videos. A written yes is the permission the
Terms ask for. The research, with every quotation:
[`docs/reference/findings/2026-11-29-youtube-rumble-contacts.md`](../../reference/findings/2026-11-29-youtube-rumble-contacts.md)
(where to ask) and
[`docs/reference/findings/2026-11-29-stream-live-status.md`](../../reference/findings/2026-11-29-stream-live-status.md)
(the rules the questions are about). The plan: [`docs/design/stream-live-status.md`](../../design/stream-live-status.md),
decision 3.

## Where it goes

Rumble publishes no developer, partnership or permissions address on any page we could read. In order:

1. **Look first at https://www.rum.group/** (Rumble's corporate site, the "About Us" link at the foot of
   rumble.com). Our research tools are not allowed to read it, so open it by hand: if it lists a
   business-development or partnerships contact, send it there instead.
2. **Otherwise email support@rumble.com**, the address Rumble's investor FAQ gives for tech support.
   Send it from a project address rather than a personal one.
3. **If there is no reply in about three weeks**, send the same letter to the Legal email shown at the
   foot of https://rumble.com/s/privacy (open the page in a browser to see the address; Rumble hides it
   from automated readers), with the subject "Permission request (not a privacy matter)". Or by post to:
   Rumble, Attn: Rumble Legal, 444 Gulf of Mexico Drive, Longboat Key, Florida 34228, United States.

Not dmca@rumble.com: that address is for copyright notices only.

**Subject line:**

```text
Permission request: embedding and live status for an open-source app (HumanityOS)
```

## The text to paste

```text
Hello Rumble team,

I am writing about HumanityOS, a free, open-source cooperative platform: website https://united-humanity.us, source code https://github.com/Shaostoul/Humanity. It is a volunteer project with no company behind it. HumanityOS is a desktop and web app with chat, profiles and a shared 3D world, and many of its people are creators.

Your Terms of Use ask for Rumble's prior written permission before any automated access to Rumble, so we are asking first, before we build anything that touches Rumble.

What we would like to do:
1. Creators can already link their Rumble channel on their HumanityOS profile and mark "I'm live" themselves, with a Watch on Rumble button that opens rumble.com. This uses nothing of Rumble's beyond a link.
2. A creator could paste their own Live Stream API address into their own copy of the app, so it turns their "I'm live" on and off by itself. The address contains their stream key, so it would stay in their encrypted vault on their own computer and never be sent to our servers or anyone else. Your help article says creators have "full reign" to use this API; we would like to confirm that an app doing this on the creator's behalf is welcome.
3. Viewers could watch a Rumble video or live stream inside the app, including on a screen in the 3D world, in Rumble's own embedded player with its controls and advertising untouched.

What we will not do: no scraping of Rumble pages; no downloading, storing or re-hosting of video; no covering, changing or blocking of your player or its ads; no tracking of which person watches which creator (a viewer's app contacts Rumble only when that person presses Watch); and no collecting of anyone's stream key on a server.

Our questions:
1. May a third-party app like ours show Rumble videos and live streams in your embedded player (rumble.com/embed/...) for people who choose to watch them there?
2. May our app find a video's embed address through your oEmbed endpoint (rumble.com/api/Media/oembed.json)? Your robots.txt keeps automated agents out of /api/, so we have not used it. If the answer is no, we will ask people to paste the embed code from Rumble's own Share > Embed button.
3. May a creator's own app read their Live Stream API address as described in point 2 above, and how often may it check? We had in mind once a minute while the app is open.
4. Does your Platform API offer a way to see whether a channel is live, and may an open-source project apply for a key? Its documentation page at player.rumble.com would not load for us.
5. Is there wording, a logo or an attribution you would like shown beside Rumble content?
6. If this should go to someone else at Rumble, could you point us to them?

A written reply, even a short one, would let us build this the way Rumble wants from the start. Thank you for your time.

[your name]
[your email]
HumanityOS: https://united-humanity.us
```

## After sending

- Keep the reply. A written yes is the "prior written permission" Rumble's Terms require; it belongs in a
  new dated finding that quotes it, and it settles the stream finding's unknown 6.
- Until then, Rumble stays as the plan has it: the creator says "I'm live" by hand or through their own
  Live Stream API address on their own computer, and a person who wants a Rumble video on a screen pastes
  Rumble's own embed code rather than the app looking it up.
