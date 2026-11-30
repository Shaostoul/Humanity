# Where these logos came from, and whose they are

**These logos are not HumanityOS's work, and none of the project's licences covers them.** Each is a
trademark of its owner (Twitch, YouTube, Rumble, Odysee, X, Bluesky, Mastodon, Threads, Reddit,
Discord, Facebook, Instagram, GitHub, Codeberg, Patreon, Ko-fi, Liberapay, SoundCloud and Spotify are
their owners' names and marks). HumanityOS shows them only to say where a link on a person's profile
goes, under each brand's own rules for that use, and their being here implies no endorsement by any
of them. The project's CC0 dedication of `assets/` and `data/`, its AGPL-3.0 licence of the code and
its CC BY-SA 4.0 licence of the documentation do not reach these files (`LICENSING.md`, the "Other
people's work" row).

## The files

- **Source:** Simple Icons, release **16.39.0** (published 2026-11-29T01:03:16Z), one file each from
  `https://cdn.jsdelivr.net/npm/simple-icons@16.39.0/icons/<slug>.svg`, pinned to that release.
- **Downloaded:** 2026-11-29, the 19 files below and nothing else, with the operator's yes ("Yes,
  let's download them. Let's make sure they're all the same size pixel wise.").
- **Changed:** nothing. Each file is the release's file byte for byte. The apps fill the shape with
  the colour `data/social/sites.json` names for it when they draw it, the files themselves stay as
  they came.
- **Checked:** every file holds shapes only (one `<path>` and a `<title>`; no script, no event
  attribute, no link or reference out), by `checkSvg` in `scripts/lib/emoji-pack.js`
  (`scripts/tests/profile-links-web.test.js` holds them to it).

| File | SHA-256 |
|---|---|
| `bluesky.svg` | `49752973164fbbf4464fbb4776f011c1eff207e5d7ad9254e031af025814eb75` |
| `codeberg.svg` | `eaf747a2f672831a4ede8f01435500340c6ee92705c80d148ec3ddcb233bce08` |
| `discord.svg` | `1d364b72c9eaf1fe37d17ca88cd8fb541308dc0f3b09e2ab3b824f380b3493d5` |
| `facebook.svg` | `b06d18d844ed621b89faffb1a33440cc0ec4f1ffea9f36191f50db19a47c59a6` |
| `github.svg` | `3bf8cceead820aec50d4ee825a3fd02c5a1cd6665cc9cf4cbf3d9c8861a204bb` |
| `instagram.svg` | `f53af2d1fc5292ba1433b5c1faf50005ce6a997fa302d1816989929f379a59dc` |
| `kofi.svg` | `864a4d997519f937a57b11b4f052c100ca31d55936936ffaec5e653283f29e52` |
| `liberapay.svg` | `f0b5f01de32255826cbf050f6c5792f54a54db266dd75d1c0c26e25a6942d601` |
| `mastodon.svg` | `b27197d1e47e19f31a80bf5d08b3dc9a8d073083436215f672e8e1016178cbe4` |
| `odysee.svg` | `177f3d69ab3e6822de0148dea524ad159c9936ee66de708939ad1863c77480f2` |
| `patreon.svg` | `19b2589a0ab396e942aac60d7a8bd84b3d8c207bae1fa668c7b2f539e31decaa` |
| `reddit.svg` | `00e5008d56567543cf956561e61d5bf9bf629f520c7488a4d9a00164c29dd8ba` |
| `rumble.svg` | `41f49b393dc0e8895e473a52ae061770ca4c68ac4aae5fb23778ca539255553c` |
| `soundcloud.svg` | `02bac3d2cb8c1091aeae61219803dadbb4364dd636e50f60567d25dfcde7c12c` |
| `spotify.svg` | `b9ec9bec7769c35643981586d6ea0d675aaf3871b32f8a291bcac7a87fff0bc1` |
| `threads.svg` | `3511f687f9a5713a3700130627f8d3611fb4cd54d3a9757071c93652c7fe16e8` |
| `twitch.svg` | `dbe27bc02a01b8d89b6259cacef328c9fa70bb13c29f38c36eb1421863f6f0b6` |
| `x.svg` | `693e68863eceb8dc9f72e2acd386ab9c20a10858dab2c076212f7084cb7a32fe` |
| `youtube.svg` | `5038808acbbc4e6edda16cbeb1cc6dec80e4e4ee4e227e039c41229fa222aa8c` |

## The licence of the drawings, and of the marks

Simple Icons releases its collection under **CC0 1.0** (its `LICENSE.md`), and its own disclaimer
says what that does not mean: "Simple Icons is released under CC0 - though that doesn't mean to imply
that all icons within the project are also CC0." CC0 itself waives no trademark: "No trademark or
patent rights held by Affirmer are waived, abandoned, surrendered, licensed or otherwise affected by
this document." Simple Icons records a licence of its own for two of these drawings, Codeberg's and
Liberapay's (CC0 1.0 both). Every mark stays its owner's trademark, used here as that owner's rules
allow, which the dated finding quotes brand by brand:
[`docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md`](../../../docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md).

## How they are drawn, and where a logo does not show

`data/social/sites.json` names each site's logo, the colour its owner's rules ask for (Rumble's own
`#84C742`, Bluesky's `#0560FF`, Liberapay's black `#1A171B` and SoundCloud's `#121212` differ from the
colour Simple Icons lists), the smallest size each owner allows, and the one tile every mark is drawn
on, the same size on both apps (`logo_tile`). Both apps keep the rules the finding sets out: YouTube's
logo only on a link to a channel, Facebook's never beside the word "Facebook", and a logo never
smaller than its owner allows. SoundCloud's seven-bar Cloudmark is allowed only from 48 pixels, more
than the tile draws, so its file is here but a SoundCloud link shows a plain icon and says why until
the tile or the logo changes.

Not here: TikTok and GitLab (their rules do not allow their logos in another app), LinkedIn (not in
Simple Icons, which left it out at Microsoft's request), Kick and Bandcamp (their rules are not read
yet). Their links show a plain icon, with the reason in words on the link's row.

## Updating

Simple Icons removes icons at brands' requests, in its major releases twice a year. Before moving to a
newer release, read its release notes for removals and follow them, re-read each brand's rules (they
change without notice), fetch only the files `data/social/sites.json` names, and update this file's
release, date and checksums.
