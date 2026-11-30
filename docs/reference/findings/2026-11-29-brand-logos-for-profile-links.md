# Real brand logos beside profile links: what each of the 24 recognised sites allows

**Research date: 2026-11-29.** Every source below was read that day (Pacific time), or, where the
live page now shows its rules only as pictures or has gone, from an Internet Archive copy whose
capture date is given. Brand rules change without notice and several of these pages carry no date
of their own, so re-read a brand's page before relying on its row here.

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** Every rule quoted here is a platform holder's own rule about its
own trademark. Whether a court would require any of it for a small, free, non-commercial app that
only shows a logo to say where a link goes (the "nominative fair use" question) was not researched
and is a lawyer's question.

Related findings, not repeated here: the Games page decided to show store names in plain words and
no logos ([`2026-10-19-games-page-art-stats-and-links.md`](2026-10-19-games-page-art-stats-and-links.md)),
the Tools page decided to ship no program logos
([`2026-10-19-tools-page-install-launch-and-icons.md`](2026-10-19-tools-page-install-launch-and-icons.md)),
and the posting and inbox rules for the same platforms are in
[`2026-11-06-social-platform-apis.md`](2026-11-06-social-platform-apis.md). This finding is about a
different use: a logo as the visible sign on a link to one person's own page on that site.

## The question

The operator decided on 2026-11-29: "Let's use their real icons. It'll be better for the users that
they see the real icons." The plan: on a person's profile, each link to one of the 24 sites in
`data/social/sites.json` shows that site's real logo, unaltered, in its official colour, next to the
site's name, linking to the person's own page on that site, with the logo shapes taken from Simple
Icons. **For each of the 24 brands, do its own rules allow that, on what conditions, and where do the
logos come from?**

## Short answer

**Simple Icons** is released under CC0 1.0, but its own disclaimer says that does not make every
icon CC0, keeps every brand's trademark rights untouched, and asks users to read each brand's
guidelines and "seek the correct permissions". **23 of the 24 sites are in Simple Icons 16.39.0**
(released 2026-11-29). **LinkedIn is not:** it was removed in December 2024 after Microsoft's legal
team told Simple Icons which Microsoft logos it could carry, and LinkedIn is now on Simple Icons'
"Forbidden Brands" list.

| # | Site | Verdict | The condition that matters most |
|---|---|---|---|
| 1 | Twitch | Allowed with conditions | Glitch only, unaltered, beside the person's channel name |
| 2 | YouTube | Allowed with conditions | Icon (not logo); only on links to a YouTube **channel**; triangle white; YouTube's brand site asks that every use be approved (operator decision) |
| 3 | Rumble | Allowed as planned (no written rules) | Use Rumble's own green, #84C742 (Simple Icons has #85C742) |
| 4 | Kick | **Unverified** | kick.com refuses our agents and no brand page was found; a person must read it |
| 5 | TikTok | **Not allowed** | "prior written permission" for any use of its logos |
| 6 | Odysee | Allowed as planned (no rules found) | Negative finding: no published logo rules |
| 7 | X | Allowed with conditions | Black or white only; X's guidelines PDF was not read |
| 8 | Bluesky | Allowed with conditions (explicitly permitted use) | Bluesky's blue is #0560FF (Simple Icons has #1185FE); blue only on white or light backgrounds |
| 9 | Mastodon | Allowed with conditions | Only for servers that run Mastodon (the three recognised hosts do); unaltered |
| 10 | Threads | Allowed with conditions | Meta asks for its own logo files (operator decision); clear space a quarter of the icon's width |
| 11 | Reddit | Allowed with conditions | OrangeRed #FF4500; Reddit's detailed rules sit in a brand site we could not read |
| 12 | Discord | Allowed as planned | "color, black or white"; never recoloured |
| 13 | Facebook | Allowed with conditions | Never the word "Facebook" beside the logo; the "f" white, never see-through on blue; Meta's own files (operator decision) |
| 14 | Instagram | Allowed with conditions | Glyph at least 29 by 29 pixels; text kept half a glyph away; Meta's own files (operator decision) |
| 15 | LinkedIn | **Not available as planned** | Not in Simple Icons; LinkedIn lets members use only its own downloaded files, under its terms (operator decision); neutral icon until then |
| 16 | GitHub | Allowed with conditions | Explicitly allowed as a "social button"; white or black only |
| 17 | GitLab | **Not allowed** | Logo requests for app screens "will generally be refused"; the name is fine |
| 18 | Codeberg | Allowed as planned | Logo artwork CC0, the mark a trademark of Codeberg e.V.; its design rules page refuses our agents |
| 19 | Patreon | Allowed as planned (explicitly permitted use) | Unaltered, digital only |
| 20 | Ko-fi | Allowed as planned (explicitly permitted use) | Unaltered |
| 21 | Liberapay | Allowed as planned | Logo CC0; black-on-yellow or black, never white-on-yellow |
| 22 | SoundCloud | Allowed with conditions | The 7-bar Cloudmark; black on light, white or orange on black; check the Simple Icons shape |
| 23 | Bandcamp | **Unverified** | bandcamp.com refuses our agents; a person must read its buttons page |
| 24 | Spotify | Allowed with conditions | Green only on black or white; otherwise black or white; at least 21 pixels |

**Rules that apply to every allowed logo** (each quoted in its brand's section): never recolour,
stretch, rotate, outline, shadow or redraw it; never combine it with another mark or word into a
new mark; never let it suggest the brand endorses the person or HumanityOS; keep it no more
prominent than the content around it; and use only the colour versions the brand names. Simple
Icons draws every icon in one colour ("Remove all colors. The icon should be monochromatic."), so a
mark whose official form has a second colour (YouTube's white triangle, Facebook's white "f") must
have that colour put back, which the implementation spec below does by drawing each icon on a white
tile.

**What needs the operator** (each is set out under "What it means for this project"):

1. **Meta (Facebook, Instagram, Threads) and LinkedIn ask for their own logo files**, and Meta's and
   LinkedIn's downloads each ask the downloader to accept their terms. Simple Icons copies are
   vector copies of the same marks. Ship the Simple Icons copies (the plan; the judgement here is
   that this is low risk for Meta's three), or have a person download the brands' own files? For
   LinkedIn, Simple Icons has nothing, so it is the brand's file (download and accept LinkedIn's
   terms) or a neutral icon.
2. **YouTube's brand site says every use must be approved through its Brand Request Form**, while
   the same site, in the same capture, lists the icon in a row of social icons linking to a channel
   as something partners should do. File the form, or rely on the written rule?
3. **Kick and Bandcamp:** a person needs to open two pages our agents may not read (listed under
   "Sources we could not reach"). Until then, a neutral icon.
4. **TikTok and GitLab:** neutral icons, with the reason on screen. Asking TikTok for written
   permission is possible but not recommended (it is per request, through TikTok's own contact).

## How the sources were read: robots.txt first

Every host's robots.txt was read before any page on it, in its own step, and obeyed. The project
treats a robots.txt that disallows ClaudeBot, anthropic-ai or Claude-Web as refusing our agents
even when it does not name Claude-User (the same reading as www.rum.group, recorded on 2026-11-29),
so those sites were not read and are listed for a person to open.

| Host | robots.txt result | What we did |
|---|---|---|
| simpleicons.org | a file with no rule against these paths | read (the page shows no text without JavaScript) |
| github.com | names Claude-User and ClaudeBot; allows the Simple Icons repository paths and /logos, crawl-delay 1 | read through the GitHub API (issues, pull requests, releases) |
| raw.githubusercontent.com, api.github.com, brand.github.com, legal.twitch.com, brand.twitch.com, brand.youtube, developers.tiktok.com, joinmastodon.org, about.meta.com, docs.codeberg.org, blog.codeberg.org, web.archive.org | no robots.txt (404), allowed | read |
| www.twitch.tv, www.youtube.com, developers.google.com, rumble.com, newsroom.tiktok.com, odysee.com, help.odysee.tv, about.x.com, docs.x.com, bsky.social, www.meta.com, redditinc.com, redditbrand.lingoapp.com, discord.com, brand.linkedin.com, handbook.gitlab.com, forgejo.org, www.patreon.com, more.ko-fi.com, en.liberapay.com, developers.soundcloud.com, developer.spotify.com, newsroom.spotify.com, lbry.com, rumblebrandkit.notion.site | allowed for every reader | read |
| rumble.support | allowed, crawl-delay 5 | read one page |
| soundcloud.com | names Claude-User; allows `/company` and disallows the rest | read `/company/media-kit` only |
| www.tiktok.com | **disallows Claude-User and ClaudeBot for the whole site** | not read |
| www.linkedin.com | **disallows Claude-User and ClaudeBot for the whole site** | not read (brand.linkedin.com is a separate host and allows) |
| www.reddit.com | **disallows every reader** | not read |
| kick.com, help.kick.com | **disallow ClaudeBot, anthropic-ai and Claude-Web** | not read |
| ko-fi.com | **disallows ClaudeBot, anthropic-ai and Claude-Web** | not read (more.ko-fi.com allows) |
| codeberg.org | **disallows ClaudeBot, anthropic-ai, Claude-Web and others** | not read |
| bandcamp.com | **disallows ClaudeBot** | not read |
| about.gitlab.com | names ClaudeBot; disallows only search, API and two other paths | not needed |
| design.gitlab.com | robots.txt redirects to a GitLab sign-in page (403) | not read |
| cdn.cms-twdigitalassets.com (X's guidelines PDF) | robots.txt redirects to another site and answers 403 | not read (also a PDF download) |
| www.tiktokbrandhub.com | no robots file (the site answers with its app page) | page read, but it shows no text without JavaScript |

## The findings

### A. Simple Icons

#### A1. The licence: CC0 1.0, which waives no trademark

Source: `LICENSE.md` in the repository, <https://github.com/simple-icons/simple-icons/blob/develop/LICENSE.md>
(read from the `develop` branch, package version 16.39.0; release 16.39.0 published
2026-11-29T01:03:16Z per the GitHub releases API).

The file is the Creative Commons CC0 1.0 Universal text. The two clauses that matter here:

> "No trademark or patent rights held by Affirmer are waived, abandoned, surrendered, licensed or
> otherwise affected by this document."

> "Affirmer disclaims responsibility for clearing rights of other persons that may apply to the Work
> or any use thereof"

#### A2. The disclaimer: not every icon is CC0, and permissions are the user's job

Source: `DISCLAIMER.md`, <https://github.com/simple-icons/simple-icons/blob/develop/DISCLAIMER.md>
(no date in the file; read 2026-11-29 from `develop`). The README asks every user to read it: "We
ask that all users read our [legal disclaimer](https://github.com/simple-icons/simple-icons/blob/develop/DISCLAIMER.md)
before using icons from Simple Icons."

> "Simple Icons is released under CC0 - though that doesn't mean to imply that all icons within the
> project are also CC0. Please see individual licenses where available."

> "Simple Icons cannot be held responsible for any legal activity raised by a brand, or users of the
> package. We ask that our users seek the correct permissions to use the icons relevant to their
> project."

> "We ask our users read these guidelines and ensure their usage of the brand's icon is in
> accordance with them."

#### A3. Removal at a brand's request, and the brands it will not carry

Same file, "Removal of Brands":

> "Should a brand wish for their icon to be removed from the package, contact `removals at
> simpleicons dot org` explaining your affiliation with the company, and reasons for removal."

> "We generally remove icons that no longer [meet our criteria] twice a year in our major releases -
> but can occasionally make exceptions for immediate removal of brands."

`CONTRIBUTING.md`, section "Forbidden Brands"
(<https://github.com/simple-icons/simple-icons/blob/develop/CONTRIBUTING.md#forbidden-brands>):

> "Some companies and organizations are excessively protective with their brands, so please don't
> consider them:"

The list that follows names Amazon / AWS, BP, Disney (including Marvel), the International Olympic
Committee, Mattel, Microchip Technology Inc., Microsoft (including C#, **LinkedIn**, Playwright and
Visual Studio), Twilio, Oracle (including Java) and Yahoo!. None of the other 23 sites is on it.

The removal requests filed as GitHub issues (23 issues with "Removal" in the title, searched through
the GitHub API) include **issue #11372, "Removal: LinkedIn"** (opened 2024-07-01, closed
2024-12-17), whose stated reason is "Another Microsoft product." It follows **issue #11236,
"Removal: All Microsoft Icons"** (opened 2024-06-16, closed 2024-06-28):

> "We have received notification from Microsoft's legal team that the only brands / products of
> theirs we can include are available at the below sources, without any edits being made:"

Requests to add LinkedIn back are closed automatically as "won't add" (for example #15076,
2026-10-12, whose bot comment points to #11236 and #11372). No removal issue names any of the other
23 sites.

#### A4. Which of the 24 are in Simple Icons, with the data it lists

Source: `data/simple-icons.json` on `develop` (3,476 icons; package.json version 16.39.0), read into
memory and filtered to the 24 titles. The slug is the file name Simple Icons uses (its `slug` field
where present, otherwise derived from the title by its rule). `source` is where Simple Icons took
the shape; `guidelines` is the brand page it links, where it has one; licence is shown only where
Simple Icons records one.

| Site | In Simple Icons | Slug | Hex | Source / guidelines it lists | Licence it records |
|---|---|---|---|---|---|
| Twitch | yes | `twitch` | 9146FF | brand.twitch.tv | none |
| YouTube | yes | `youtube` | FF0000 | youtube.com brand resources | none |
| Rumble | yes | `rumble` | 85C742 | rumble.com | none |
| Kick | yes | `kick` | 53FC19 | kick.com | none |
| TikTok | yes | `tiktok` | 000000 | tiktok.com | none |
| Odysee | yes | `odysee` | EF1970 | Odysee press kit post | none |
| X | yes | `x` | 000000 | x.com; guidelines about.x.com brand toolkit | none |
| Bluesky | yes | `bluesky` | 1185FE | bsky.social press FAQ | none |
| Mastodon | yes | `mastodon` | 6364FF | Mastodon's own repository; guidelines joinmastodon.org/branding | none |
| Threads | yes | `threads` | 000000 | meta.com brand resources | none |
| Reddit | yes | `reddit` | FF4500 | redditinc.com/brand | none |
| Discord | yes | `discord` | 5865F2 | discord.com/branding | none |
| Facebook | yes | `facebook` | 0866FF | about.meta.com brand resources | none |
| Instagram | yes | `instagram` | FF0069 | about.meta.com brand resources | none |
| LinkedIn | **no** | n/a | n/a | removed (A3) | n/a |
| GitHub | yes | `github` | 181717 | github.com/logos | none |
| GitLab | yes | `gitlab` | FC6D26 | GitLab press kit; GitLab trademark guidelines | none |
| Codeberg | yes | `codeberg` | 2185D0 | Codeberg Design repository | CC0-1.0 |
| Patreon | yes | `patreon` | 000000 | patreon.com/brand | none |
| Ko-fi | yes | `kofi` | FF6433 | more.ko-fi.com/brand-assets | none |
| Liberapay | yes | `liberapay` | F6C915 | en.liberapay.com/about/logos | CC0-1.0 |
| SoundCloud | yes | `soundcloud` | FF5500 | press.soundcloud.com | none |
| Bandcamp | yes | `bandcamp` | 408294 | bandcamp.com/buttons | none |
| Spotify | yes | `spotify` | 1ED760 | Spotify developer design guidelines | none |

#### A5. How the shapes are made

`CONTRIBUTING.md`: "Remove all colors. The icon should be monochromatic." Shapes are also refitted
to a 24 by 24 box. Some are copied from the brand's vector file, some traced: the SoundCloud update
(issue #10980, 2024-05-21) says "SVG manually traced from PNG", and its pull request #11000 (merged
2024-05-29) says "SVG logo is taken from the website header." Last changes to the shapes used here,
from the GitHub API: Twitch 2020-01-21, YouTube 2021-01-04, Discord 2021-05-14, Facebook 2023-10-08,
Instagram 2024-01-11, SoundCloud 2024-05-29, X 2025-09-29, Bluesky 2025-09-30; Rumble and Kick
unchanged since added (2023).

### B. The 24 brands

#### 1. Twitch: allowed with conditions

Sources: Twitch Trademark Guidelines, <https://legal.twitch.com/legal/trademark/>, "Last modified on
07/11/2018". Twitch Terms of Service section 15, <https://legal.twitch.com/legal/terms-of-service/>,
"Last modified on 08/12/2026". Brand assets page <https://brand.twitch.com/> (server date 2026-10-20;
offers only a download, not opened). Colour from the Internet Archive copy of brand.twitch.tv
captured 2024-01-11.

- What the guidelines allow: "Do use Twitch Brand Assets to refer to Twitch, our services and
  websites, our apps and anything else we offer." "It is acceptable to use the Glitch logo, if
  followed by your channel name, on social media accounts." "However, you may use the Glitch logo
  alongside your channel name to reference your channel on Twitch." No written permission is needed
  for what the page allows: "If there is express language on this page stating that you can use
  particular Twitch Brand Assets, advance written permission is not necessary."
- What is not allowed: "Don’t modify or alter Twitch Brand Assets in any way, such as changing the
  color or design of our logos, app icons, or screen shots." "Don’t use Twitch Brand Assets in a way
  that suggests an affiliation, partnership, sponsorship or endorsement by or with Twitch." And: "We
  generally do not approve the use of the Twitch logos in third-party marketing materials." (its
  list includes "Websites"; a link on a person's profile is not marketing, which is a judgement).
- The Terms of Service tie use to those guidelines: "Any use of these trademarks must be in
  accordance with the Twitch Trademark Guidelines."
- Files: "Thank you for finding our correct brand assets instead of downloading fanart from 2017."
  The guidelines link a "social media icon page", which answered 404 on legal.twitch.com and 403 on
  www.twitch.tv.
- Colour: "Twitch Purple #9146FF" (archived brand site), the same value as Simple Icons.
- Not established: which single-colour Glitch versions Twitch's asset pack contains (the pack is a
  download and was not opened).
- **Verdict: allowed with conditions.** The Glitch only (never the wordmark), unaltered, in Twitch
  Purple, beside the person's channel name.

#### 2. YouTube: allowed with conditions, and an approval question

Sources: YouTube's brand site now lives at <https://brand.youtube/> (server date 2026-09-03), whose
icon, logo, colour and channel-promotion pages show their rules **as pictures only** (the icon page's
image names are "core" and "mono" versions, "clear-space" and six "misuse" examples). The last text
version is the Internet Archive copy of
<https://www.youtube.com/howyoutubeworks/resources/brand-resources/> captured **2025-07-01**, quoted
below. Also the YouTube API Services Branding Guidelines,
<https://developers.google.com/youtube/terms/branding-guidelines>, "Last updated 2025-08-20 UTC"
(written for apps that use YouTube's API, which this feature does not).

- The social icon rule: "The YouTube Icon can only be used in social media assets when it links to a
  YouTube channel." "Important: The only time a Logo or Icon can be made a link is when the
  destination URL is a YouTube channel." Partners should "Use the YouTube Icon within a social Icon
  lineup". The API guidelines agree: "You should use a YouTube Icon in a panel of social media icons".
- Colours: "The triangle in the red icon must always be white." Do not "Use colors other than YouTube
  Red, Almost Black, or White." For monochrome logos, "In monochrome logos the icon is the same color
  as the wordmark (either Almost Black or White). The triangle in the icon is knocked out so the
  background shows through." Colour values on the same page: YouTube Red #FF0000, White #FFFFFF,
  Almost Black #282828. The API guidelines: "You cannot modify the colors of the YouTube logos or
  YouTube Icons and should present those images on a single, solid background color that complements
  the overall creative or surrounding."
- Size and space: "The clear space around the logo icon must be equal to or greater than the size of
  the triangle within the icon." "The minimum height for digital media is 20 dp (20 px)"
- **Approval, where the sources pull in two directions:** the brand site says "Every use and
  application of the YouTube brand must be approved through the form below." and "Note: Any usage of
  YouTube brand elements needs special approval and must be submitted in English through the Brand
  Use Request Form for review." The API guidelines, for API apps, say "You do not need special
  approval to use YouTube APIs or to promote API functionality in your application." Our feature is
  not an API app, so the brand site's words are the ones that apply; whether YouTube expects a form
  for a social icon linking to a channel, which its own page lists as a "Do", the sources do not
  settle. That is the operator's decision (see the end).
- **Verdict: allowed with conditions.** The icon (not the logo with the wordmark), only on links to
  a YouTube channel (a video link gets a neutral icon), red with a white triangle or White or Almost
  Black with the triangle knocked out, at least 20 px, clear space at least the triangle's size.

#### 3. Rumble: allowed as planned (no written rules), with Rumble's own green

Sources: Rumble's knowledge base, "Rumble Logos & Toolkit", <https://rumble.support/help/toolkit>,
"Last updated on 06 Dec, 2024"; the toolkit it links,
<https://rumblebrandkit.notion.site/Rumble-Brand-Toolkit-35053f3ac2bc43c3bf188fc6c4cda06a> (last
edited 2026-08-31 per the page's own data); Rumble's Terms, <https://rumble.com/s/terms>, "Last
modified September 1, 2026". The corporate site www.rum.group refuses our agents.

- The knowledge base invites creators to use the logos: "Time to grab the updated logos and retire
  those old ones from your channel, social media, or anywhere else they’ve been hanging out." The
  toolkit calls itself the place for "all the assets and suggested material to represent the Rumble
  brand" and offers the logo, a reverse logo, a white logo, the icon, a brandmark and a white
  brandmark. It has no do's or don'ts.
- Colour: the toolkit gives "Rumble Green HEX Code #84c742". Simple Icons lists 85C742.
- Terms: "You will not display or use the Rumble Marks, in any manner that would constitute
  infringement of Rumble's rights, without Rumble's prior permission."
- **Verdict: allowed as planned.** Unaltered; use Rumble's own #84C742 rather than Simple Icons'
  #85C742; a white brandmark exists for dark backgrounds.

#### 4. Kick: unverified

kick.com and help.kick.com disallow ClaudeBot, anthropic-ai and Claude-Web in robots.txt, so
neither was read. Web searches found no brand or logo page from Kick itself, only third-party logo
sites. Simple Icons lists hex 53FC19, sourced from kick.com. **Negative finding as far as we could
look; a person must check** kick.com (its footer and its terms) for brand rules. Until then, a
neutral icon.

#### 5. TikTok: not allowed

Source: TikTok for Developers, "Design Guidelines",
<https://developers.tiktok.com/docs/en/getting-started-design-guidelines>, "Last updated August 4,
2026". www.tiktok.com disallows Claude-User and ClaudeBot for the whole site; the "TikTok Brand and
Use Guidelines" link leads to www.tiktokbrandhub.com, which shows no text without JavaScript.

> "You may not use TikTok logos, icons, symbols, or designs, without our prior written permission."

> "Please carefully read our official TikTok Brand and Use Guidelines. You must adhere to these
> guidelines."

**Verdict: not allowed** without TikTok's written permission. Neutral icon, with the reason on screen.

#### 6. Odysee: allowed as planned (no published rules found)

No brand guideline or logo policy from Odysee was found. Simple Icons' source is an Odysee post,
`odysee.com/@OdyseeHelp:b/odyseepresskit:b`, which shows nothing without JavaScript; help.odysee.tv
has no brand page; LBRY's trademark policy on lbry.com covers the LBRY marks, not Odysee's. **Negative
finding.** Judgement: an unaltered icon in the colour Simple Icons took from Odysee's press kit
(EF1970), linking to the person's channel, is a plain reference to the site; revisit if Odysee
publishes rules.

#### 7. X: allowed with conditions

Sources: the X brand toolkit, <https://about.x.com/en/who-we-are/brand-toolkit>, answers 403 with a
JavaScript challenge; its Internet Archive copy captured **2026-11-04** still reads "Twitter" in its
text. X's developer documentation,
<https://docs.x.com/x-for-websites/web-intents/image-resources.md> (server date 2026-11-30 UTC).

- The toolkit offers lockups for showing an account: "We’ve created these logo lockups with a
  hashtag or username to make it easier for you to show that your account or hashtag is on Twitter."
- Its terms: "By using the Twitter trademarks and resources on this site, you agree to follow the
  Twitter Trademark Guidelines in our Brand Guidelines". The Brand Guidelines are a PDF on
  cdn.cms-twdigitalassets.com, **not read** (see "Sources we could not reach").
- Developer docs: "Download current X logo assets (including various sizes and colors) directly from
  the official [brand toolkit](https://about.x.com/en/who-we-are/brand-toolkit)."
- **Verdict: allowed with conditions.** Unaltered; black on light backgrounds, white on dark (Simple
  Icons lists 000000). The colour rule comes only from search summaries of the PDF, so a person
  should read the PDF once.

#### 8. Bluesky: allowed with conditions (the exact use is pre-approved)

Sources: Bluesky Trademark Policy, <https://bsky.social/about/support/trademarks>, and Brand
Guidelines, <https://bsky.social/about/support/branding>, both "Last Updated: May 15, 2026"; Brand
Assets, <https://bsky.social/about/support/icons>.

> "4.1. Social media identification. Using the Bluesky butterfly logo as a social media icon to link
> to your Bluesky profile on a website, business card, email signature, presentation slide, or
> similar material, provided that: (a) the logo is used in its official form as provided in the
> Bluesky Brand Guidelines; and (b) the logo functions as a link to your Bluesky profile or, where a
> hyperlink is not possible, appears adjacent to your Bluesky handle."

The Brand Guidelines: "You do not need permission to use the Bluesky butterfly as a social media
icon, provided that:" "You use the official butterfly symbol or a standard monochrome (black or
white) variant" and "The icon is sized consistently with other social media icons displayed
alongside it". The prominence rule is lifted for this use: "Section 8.2 applies to all uses except
social media icon use under Section 4.1."

- Colours: "Blue Use on white or light backgrounds where a single-color mark is needed." "Blue500
  Blue #0560FF Primary brand color". "When reproducing the butterfly logo in color, use only the
  official color values above. Do not substitute, tint, or approximate." Simple Icons' 1185FE is not
  one of them. Do: "Use a monochrome (black or white) variant when displaying alongside other social
  media icons".
- Not allowed: "7.3. Modified logos. Altering, distorting, or combining Bluesky logos with other
  logos, icons, or design elements." Don't: "Recreate or redraw the logo".
- Space: "The minimum clear space on all sides is equal to the butterfly logo."
- **Verdict: allowed with conditions.** Blue #0560FF only on white or light backgrounds, otherwise
  white or black; the Simple Icons shape must match Bluesky's own file (compare by eye).

#### 9. Mastodon: allowed with conditions

Sources: Mastodon Trade Mark Policy, <https://joinmastodon.org/trademark>, "Last updated August 12,
2026"; Brand Toolkit, <https://joinmastodon.org/branding> (no date).

- Scope: "To use our trade marks beyond what is considered "fair" or "nominative" use, you must
  follow these guidelines."
- "Only use the Mastodon marks to accurately identify those goods or services that are built using
  the Mastodon software." "You may use the Mastodon marks when embedding or otherwise displaying user
  generated content published using the Mastodon software." "Do not change or modify the Mastodon
  marks." "Mastodon logos cannot be used in a way that might suggest affiliation with or endorsement
  by Mastodon."
- The policy also says that using the marks under it means agreeing to New York courts and to
  indemnify Mastodon GmbH; that applies to uses beyond fair or nominative use.
- Colours: main colour #6364FF (with #563ACC and others in its palette); "Use a black or white version
  of the logo when contrast can not be maintained with the main logo". Space: "At least 36px on all
  sides please."
- **Verdict: allowed with conditions.** Show it only for links to servers that run Mastodon (the
  three hosts `sites.json` recognises do; a link to another fediverse server gets a neutral icon);
  unaltered; #6364FF, or black or white where contrast needs it.

#### 10. Threads: allowed with conditions

Source: Meta Brand Resource Center, "Threads brand overview", <https://www.meta.com/brand/resources/threads/>
(no date; the page says "More detailed guidelines are coming soon.").

> "Anyone using assets for Threads should only use the logos found on our Brand Resource Center site
> and follow these guidelines."

> "To determine the clear space needed, note the width of the icon and divide by 4."

> "Only those planning to use assets for Threads in any broadcast, radio, out-of-home advertising or
> print larger than 8.5 x 11 inches (A4 size) need to request permission."

The logo pack downloads only after ticking "I have read and accept the applicable guidelines and
other terms for use." No colour rule in text. **Verdict: allowed with conditions:** no permission
needed for this use; clear space a quarter of the icon's width; black or white; whether a Simple
Icons copy counts as a logo "found on our Brand Resource Center site" is the operator decision.

#### 11. Reddit: allowed with conditions (details unread)

Source: Reddit Inc brand page, <https://redditinc.com/brand> (server date 2026-11-20). Its "Brand
guidelines" and "Logo assets" links go to a brand site at redditbrand.lingoapp.com that shows no
text without JavaScript. www.reddit.com refuses every reader.

> "our logo consists of a stylized Snoo head contained within an OrangeRed (#FF4500) conversation
> bubble, typically paired with the Reddit wordmark."

The logo assets are described as "Our logo, wordmark, & share icons", and "If you would like to use
our brand in a commercial project, please contact licensing@reddit.com" (this project is not
commercial). **Verdict: allowed with conditions:** unaltered, OrangeRed #FF4500, no endorsement; a
person should read the "Logo" page of Reddit's brand site once for its share-icon rules.

#### 12. Discord: allowed as planned

Source: Discord's Brand Guidelines, <https://discord.com/branding> (server date 2026-11-24).

> "Feel free to use our logo in color, black or white."

> "Use these only when the Discord brand is clearly visible or has been well established elsewhere."
> (said of the symbol on its own)

> "Please do not edit, change, distort, recolor, or reconfigure the Discord logo."

> "Use the Discord Marks to inform people that you are a Discord user and/or that you have a Discord
> server, but such use must comply with these Brand Guidelines and cannot imply that you are
> Discord, or somehow sponsored by or acting on behalf of Discord."

> "Use the Discord Marks and Brand Assets only on digital assets (i.e. in a digital-only capacity)."

Colour: Blurple #5865F2 (same as Simple Icons). **Verdict: allowed as planned:** the symbol with the
name "Discord" beside it makes the brand clear; unaltered; Blurple, black or white.

#### 13. Facebook: allowed with conditions

Source: Meta Brand Resource Center, Facebook logo, <https://www.meta.com/brand/resources/facebook/logo/>,
"Updated December 2024".

- Colours: "Our primary expression of the logo is in Facebook Blue with a white ‘f’." Over imagery,
  "The ‘f’ is always white in this case, never transparent." "Our secondary expression of the logo is
  in white with a transparent ‘f’." "Do not recolor our logo to your own brand colors." The page gives
  no hex value in its text; Simple Icons lists 0866FF.
- **The word beside it:** under "DON'T write the word ‘Facebook’ next to the logo", the page says
  "Do not connect any other words to the logo." And: "The logo should always be at least half a logo
  distance away from any other content."
- Size: "The minimum logo size for digital applications is 16px wide." Clear space is a quarter of
  the logo's width.
- The use itself: "You may also use the "f" logo to drive to your presence on Facebook."
- Files: "Any logos or images found elsewhere on the web are not approved for use." The logo pack
  downloads after ticking the same acceptance box as Threads.
- **Verdict: allowed with conditions.** Never the visible word "Facebook" beside the logo (the name
  goes in the hover text and the screen reader label; the visible text, if any, is the person's
  handle, half a logo away); the "f" white on Facebook Blue, or the white logo with a see-through "f";
  at least 16 px; Meta's files question for the operator.

#### 14. Instagram: allowed with conditions

Sources: Meta Brand Resource Center, Instagram,
<https://www.meta.com/brand/resources/instagram/instagram-brand/> (no date). The glyph page,
`www.meta.com/brand/resources/instagram/icons/`, now answers 404; its text is quoted from the
Internet Archive copy captured **2026-06-16**.

- The use: "Use the glyph to point to your presence on Instagram." "The glyph should always be paired
  with a call to action button (example: Follow us on Instagram!), unless you’re showing it in a
  lineup of social media icons."
- Colours: "You can change the glyph to any solid color, as long as all other aspects of its design
  stay the same. We recommend showing the glyph in black or white."
- Size and space: "Always maintain their set proportions and never show the glyph smaller than 29x29
  pixels." "Determine the minimum clear space around the glyph by measuring one half of the glyph’s
  size on all sides." The examples include "DON'T place copy too close to the glyph."
- Files and permission: "Anyone using Instagram’s assets should only use the logos and screenshots
  found on our Brand Resource Center site and follow these guidelines." Permission is needed only for
  broadcast, radio, outdoor advertising and large print.
- Other networks: "Don’t mention other social networks in the same spot as Instagram and/or Facebook,
  unless it’s a general “Follow us on...” call to action." A profile's list of links is that kind of
  list (judgement).
- **Verdict: allowed with conditions.** The glyph (not the app icon), any one solid colour (Simple
  Icons' FF0069 qualifies; black or white is Instagram's preference), at least 29 by 29 pixels, text
  at least half a glyph away; Meta's files question for the operator.

#### 15. LinkedIn: not available as planned

Sources: LinkedIn Brand Guidelines, "[in] Logo", <https://brand.linkedin.com/in-logo>, and "Legal",
<https://brand.linkedin.com/policies> (server date 2026-11-21). Not in Simple Icons (A3).

> "LinkedIn members are allowed to use the [in] Logo only in the following ways:"

The list includes "As a hyperlink to your LinkedIn profile, company page, and/or group page." and
"In a series of social media icons showing your participation in those sites."

> "Modify the color or the shape of the [in] Logo. You may only use the approved color variations
> provided for download or email trademarkrequest@linkedin.com for special requests." (under "Please
> Do Not")

> "LinkedIn members may only use the [in] Logo in three color variations: blue, black, and white."

> "By downloading this logo, you agree to comply with the terms of the LinkedIn Brand and User
> Agreements."

> "Any logos or images found elsewhere on the web are not approved for use."

**Verdict: not available as planned.** LinkedIn's words cover a member's own link in a row of social
icons, which is what a profile link is, but only with LinkedIn's own downloaded files, and that
download means accepting LinkedIn's terms. Simple Icons will not carry it. So: a neutral icon, with
the reason on screen, unless the operator decides a person should download LinkedIn's file and
accept its terms.

#### 16. GitHub: allowed with conditions (the exact use is listed)

Source: GitHub Brand Toolkit, Logo, <https://brand.github.com/foundations/logo> (github.com/logos
redirects here; server date 2026-11-20).

> "Use the Invertocat logo as a social button to link to your GitHub profile or project."

> "The Invertocat and our wordmark should only appear in white, black, or in few cases grey or green."

> "Do not modify the permitted GitHub logos, including changing the color, dimensions, or combining
> with other words or design elements."

> "Use the permitted GitHub logos less prominently than your own company or product name or logo."

**Verdict: allowed with conditions:** the Invertocat, white or black (Simple Icons' 181717 is a
near-black), less prominent than the profile's own content.

#### 17. GitLab: not allowed

Source: GitLab Trademark Guidelines,
<https://handbook.gitlab.com/handbook/marketing/brand-experience/trademark-guidelines/> (the
brand-activation address redirects here), "Date of last revision: 2024/07/03"; page last modified
October 28, 2026.

> "Use of the Logos is not permitted under these Guidelines, except for the limited purpose set out
> in Section 3.1. below."

> "Requests to use the Logos in or on marketing materials (including websites, brochures, and
> presentations), social media, and website/application sign-in buttons, user interfaces for
> products, integrations, or deployments, and merchandise or other physical items, will generally be
> refused."

(Section 3.1 is about distributing unmodified GitLab Community Edition software.) The name may be
used to refer to GitLab truthfully; when it is, the guidelines ask for this statement near its first
or most prominent mention, "GITLAB is a trademark of GitLab Inc. in the United States and other
countries and regions", and a TM symbol. **Verdict: not allowed.** Neutral icon, the word "GitLab",
the reason on screen; whether a link label needs GitLab's statement is a judgement (a trademark
notice in Credits is the low-cost answer).

#### 18. Codeberg: allowed as planned

Sources: Forgejo's documentation licence page, <https://forgejo.org/docs/latest/license/> (server date
2026-11-27), and Simple Icons' data, which records licence CC0-1.0 for Codeberg's icon. codeberg.org,
where the Codeberg Design repository and its do's and don'ts live, refuses our agents.

> "The Codeberg logos in this website are by @mray, licensed under CC0 1.0."

> "Codeberg and the Codeberg Logo are trademarks of Codeberg e.V."

**Verdict: allowed as planned:** the artwork is CC0, the mark is Codeberg e.V.'s trademark, so use it
unaltered in its blue (2185D0 per Simple Icons) and only to point at Codeberg. Search summaries of the
Design repository mention not deforming the logo and not tinting it; a person should read it once.

#### 19. Patreon: allowed as planned (the exact use is listed)

Source: Patreon, "Brand assets and guidelines", <https://www.patreon.com/brand> (no date).

> "You are always allowed to use the above Patreon Marks to inform people that you are a Patreon
> creator and/or that you have a Patreon presence."

> "Use Patreon Marks only on digital assets i.e. in a digital only capacity"

Not allowed: "Altering, distorting or modifying Patreon Marks in violation of our Brand Guidelines,
including adding other terms to Patreon Marks to create new words." And "Don’t use the logo in a word
or sentence." No colour rule in text (Simple Icons lists 000000). **Verdict: allowed as planned:**
unaltered, black on light backgrounds (whether the asset pack has a white version was not checked).

#### 20. Ko-fi: allowed as planned (the exact use is listed)

Source: Ko-fi Brand Assets, <https://more.ko-fi.com/brand-assets> (server date 2026-11-10). Ko-fi's
help article on using its logo answered 403; ko-fi.com refuses our agents.

> "Use these logos, buttons, and cups to help spread the word about your page. Please make sure
> you’re following the content guidelines."

Its colour list includes #FF6433 (Simple Icons' value). **Verdict: allowed as planned:** a link to a
person's Ko-fi page is spreading the word about their page; unaltered, #FF6433.

#### 21. Liberapay: allowed as planned

Source: Liberapay, "Logos", <https://en.liberapay.com/about/logos>.

> "It's usually colored black-on-yellow or just black. We used a white-on-yellow variant in the past,
> but it's now phased out as its contrast was deemed too low."

> "The Liberapay yellow is #f6c915, the black is #1a171b."

> "The Liberapay logo is pretty much free of copyright thanks to the CC0 Public Domain Dedication, so
> you are allowed to distribute it and modify it without asking our permission. However, the
> Liberapay logo is part of the Liberapay trademark, so you can't use it to represent your own
> products."

The page says it is meant for people who "want to add custom links to your Liberapay profile in your
website". **Verdict: allowed as planned:** black-on-yellow or black; never white-on-yellow (which a
yellow Simple Icons shape on a white background would produce, so use black #1A171B there).

#### 22. SoundCloud: allowed with conditions

Sources: SoundCloud Media Kit, <https://soundcloud.com/company/media-kit> (server date 2026-10-09);
SoundCloud Developers, "Buttons & Logos", <https://developers.soundcloud.com/docs/api/buttons-logos>.
The "Social icons" page it links, soundcloud.com/pages/widgets, is outside what SoundCloud's
robots.txt lets Claude-User read.

> "The 7 Bar Cloudmark is the oﬃcial symbol of SoundCloud. Please do not use the previous 13 bar
> horizontal logo, or the legacy orange logo."

> "The SoundCloud logo comes in two colors: Black and White. The black logo is our primary color way,
> and it should primarily be used on an orange background. The white logo should primarily be used on
> a black background."

> "Stick to the basic rule of light logo & dark background / dark logo & light background, and avoid
> altering them."

The developer page: "Use a light logo on a dark background, or a dark logo on a light/orange
background. Do not alter, recolor, or distort the logo."

The media kit's colour combinations "On solid" include "Black on white" and "Orange on Black" (with
SoundCloud Orange #FF5500 and Black #121212); minimum sizes: the 7-bar Cloudmark symbol 48 px, and a
6-bar favicon form from 24 px to 64 px. **Verdict: allowed with conditions:** black (#121212) on white
or light, white or orange on black; the Simple Icons shape (updated 2024-05-29) must be checked by eye
against the current Cloudmark, and against the 6-bar favicon form at sizes under 48 px.

#### 23. Bandcamp: unverified

bandcamp.com disallows ClaudeBot, so bandcamp.com/buttons (Simple Icons' source) was not read, and no
Bandcamp help page on logos was found. Search summaries say the buttons page offers buttons in black,
green, grey and aqua; that is not a reading of Bandcamp's words. **A person must read**
<https://bandcamp.com/buttons>. Until then, a neutral icon.

#### 24. Spotify: allowed with conditions

Source: Spotify for Developers, "Design & Branding Guidelines",
<https://developer.spotify.com/documentation/design> (no date). These are written for developers who
integrate Spotify; the page says "By using these resources, you accept our Developer Terms of
Service."

> "Use the icon on its own only if you do not have enough room for the full logo or in cases when the
> Spotify brand has already been established."

> "The Spotify green logo should only be used on a black or white background, for any other
> background you should use a monochrome logo."

> "The Spotify icon should never be smaller than 21px in digital or 6mm in print."

Clear space: "The exclusion zone is equal to half the height of the icon". Also: "Don't use the
Spotify brand together with any other brand or in any co-branded communications. Pairing of brands is
not permitted under our Developer Terms." (Judgement: a list of a person's links is not co-branding.)
No hex in the page text; Simple Icons lists 1ED760. **Verdict: allowed with conditions:** the icon
with the name "Spotify" beside it (the brand established), green only on black or white, otherwise
black or white, at least 21 px.

## Implementation spec

For whoever builds this into the Profile page (`src/gui/pages/profile_links.rs` and
`web/shared/profile-links.js`). No icons were downloaded for this finding.

**One rendering rule (recommended, a judgement):** draw each allowed icon in its brand colour on a
small **white (#FFFFFF) tile**. White is the primary or allowed background for every allowed brand
read (Facebook "on white" is its primary use, LinkedIn's preferred, Bluesky's blue and Spotify's green
are allowed on white, SoundCloud lists black on white), and it puts back the second colour Simple Icons
removed: YouTube's knocked-out triangle and Facebook's knocked-out "f" show the white tile, which is
exactly the official form. One rule, no per-theme variants. Then:

- **Glyph size at least 29 px** (Instagram's floor; it also covers YouTube 20, Facebook 16, Spotify
  21, SoundCloud's favicon form 24).
- **Text at least half a glyph away** from the icon (Facebook, Instagram, Spotify).
- **Label:** the person's handle where the app knows it (Twitch asks for the Glitch "followed by your
  channel name"); the site's name in the hover text and the screen reader label. **Facebook never
  shows the word "Facebook" beside its logo.**
- **The link must go to the person's page on that site.** YouTube: only channel addresses
  (`/@name`, `/channel/`, `/c/`, `/user/`) get the icon; a video link gets the neutral icon.
  Mastodon: only the recognised Mastodon hosts.
- **Never** recolour, outline, shadow, animate, rotate, stretch or combine an icon, and never make
  one the most prominent thing on the page.

| Site | Slug | Simple Icons hex | Colour to draw on the white tile | Other condition |
|---|---|---|---|---|
| Twitch | `twitch` | 9146FF | #9146FF | Glitch beside the channel name |
| YouTube | `youtube` | FF0000 | #FF0000 (triangle shows white) | channel links only; approval question |
| Rumble | `rumble` | 85C742 | **#84C742** (Rumble's toolkit) | |
| Kick | `kick` | 53FC19 | neutral icon until verified | |
| TikTok | `tiktok` | 000000 | **neutral icon** (not allowed) | reason on screen |
| Odysee | `odysee` | EF1970 | #EF1970 | |
| X | `x` | 000000 | #000000 | |
| Bluesky | `bluesky` | 1185FE | **#0560FF** (Bluesky's own) | shape matches Bluesky's file |
| Mastodon | `mastodon` | 6364FF | #6364FF | Mastodon hosts only |
| Threads | `threads` | 000000 | #000000 | Meta files question |
| Reddit | `reddit` | FF4500 | #FF4500 | |
| Discord | `discord` | 5865F2 | #5865F2 | |
| Facebook | `facebook` | 0866FF | #0866FF ("f" shows white) | no word "Facebook" beside it; Meta files question |
| Instagram | `instagram` | FF0069 | #FF0069 (or #000000) | glyph at least 29 px; Meta files question |
| LinkedIn | none | none | **neutral icon** (not in Simple Icons) | reason on screen; operator decision |
| GitHub | `github` | 181717 | #181717 | |
| GitLab | `gitlab` | FC6D26 | **neutral icon** (not allowed) | reason on screen; the name is fine |
| Codeberg | `codeberg` | 2185D0 | #2185D0 | |
| Patreon | `patreon` | 000000 | #000000 | |
| Ko-fi | `kofi` | FF6433 | #FF6433 | |
| Liberapay | `liberapay` | F6C915 | **#1A171B** (Liberapay's black; yellow on white would read as the retired white-on-yellow) | |
| SoundCloud | `soundcloud` | FF5500 | **#121212** ("Black on white") | check the shape is the current Cloudmark |
| Bandcamp | `bandcamp` | 408294 | neutral icon until verified | |
| Spotify | `spotify` | 1ED760 | #1ED760 | |

**Data, not code (infinite-of-X):** the slug, the colour and any withheld reason belong in
`data/social/sites.json` beside each site (for example a `logo` object with `slug` and `color`, or a
`logo_withheld` key pointing at an `en.json` string), so a brand changing its rules is a data edit.

**Licences:** the project's data folder is CC0 and its code AGPL-3.0, and **neither may be claimed
over these logos**: Simple Icons' own CC0 waives no trademark and says not every icon is CC0. Keep the
logo shapes in their own file with a notice that they are trademarks of their owners, used only to
show where a link goes, implying no endorsement; add Simple Icons to `LICENSES.md` and
`data/credits.ron`; and carve the file out in `LICENSING.md`. Each Simple Icons update: check the
release notes for removals (it removes icons in major releases, twice a year) and follow them.

**Words on screen for a withheld logo** (draft, to go through `node scripts/i18n-add.js`; the
project's rule is to name the kind of reason, and each of these is a platform holder's rule, not a
law):

- TikTok: "TikTok's rules say no one may use its logo without TikTok's written permission, so a plain
  icon stands in. This is TikTok's rule, not a law."
- GitLab: "GitLab's trademark rules do not allow its logo in other apps, so a plain icon stands in.
  This is GitLab's rule, not a law."
- LinkedIn: "LinkedIn lets people use its logo only from files LinkedIn hands out under its own terms,
  and the open icon set HumanityOS uses left LinkedIn out at Microsoft's request. So a plain icon
  stands in. This is LinkedIn's rule, not a law."
- Kick, Bandcamp (until a person reads their pages): "We have not yet been able to read this site's
  rules for its logo, so a plain icon stands in for now."

## What is still unknown, and what would settle it

- **Whether a Simple Icons copy counts as the brand's "official form" or a logo "found on" the
  brand's site.** Meta (Facebook, Instagram, Threads), LinkedIn and Bluesky ask for their own files;
  Simple Icons' shapes are flattened to one colour, refitted to 24 by 24, and sometimes traced. Only
  the brands can say. Settled by an email to each (free, slow), or avoided by having a person download
  each brand's own file (Meta's and LinkedIn's ask the downloader to accept their terms).
- **Whether YouTube expects its Brand Request Form for a social icon that links to a channel.**
  Settled by filing the form (free; English, with a mock-up).
- **YouTube's current rules in words.** The live brand site shows them as pictures; the text quoted
  is from the 2025-07-01 archive. Settled by a person looking at the pictures on brand.youtube.
- **Instagram's current glyph rules.** The glyph page now answers 404; the text is from the
  2026-06-16 archive. Settled when Meta republishes it, or by the logo pack's own guide.
- **Kick's and Bandcamp's rules,** and the detailed pages for Reddit, TikTok, X, Codeberg and Twitch's
  colour versions: all listed below, each settled by a person reading one page or file.
- **Whether any of these rules binds a small free app at all,** or whether showing a logo only to say
  where a link goes is lawful without them (nominative fair use and its equivalents). A lawyer's
  question; not researched.

## Sources we could not reach

| URL | Why | What we hoped to get |
|---|---|---|
| https://kick.com/ (footer, terms), https://help.kick.com/ | robots.txt disallows ClaudeBot, anthropic-ai, Claude-Web | any Kick brand or logo rule |
| https://bandcamp.com/buttons | robots.txt disallows ClaudeBot | Bandcamp's terms for its logo and buttons |
| https://codeberg.org/Codeberg/Design | robots.txt disallows ClaudeBot and others | Codeberg's logo do's and don'ts and colours |
| https://ko-fi.com/, https://help.ko-fi.com/hc/en-us/articles/360007169493-Can-I-use-the-Ko-fi-logo-to-promote-my-page | ko-fi.com refuses our agents; the help article answered 403 | Ko-fi's own words on using its logo |
| https://www.tiktok.com/ (any page), https://www.tiktokbrandhub.com/ | www.tiktok.com disallows Claude-User; the brand hub shows no text without JavaScript | the TikTok Brand and Use Guidelines |
| https://about.x.com/en/who-we-are/brand-toolkit (live), X's Brand Guidelines PDF on cdn.cms-twdigitalassets.com | 403 JavaScript challenge; the PDF host's robots.txt answers 403, and it is a download | X's logo colour and spacing rules |
| https://redditbrand.lingoapp.com/s/Logo-d9x3n2/ | no text without JavaScript | Reddit's share-icon rules |
| https://www.reddit.com/ | robots.txt disallows every reader | none needed |
| https://www.linkedin.com/ | robots.txt disallows Claude-User | none needed (brand.linkedin.com was read) |
| https://brand.youtube/youtube-icon/ and its sister pages | rules shown as pictures only | the current icon rules in words |
| https://www.meta.com/brand/resources/instagram/icons/ | 404 (read from the archive instead) | the current glyph rules |
| Twitch's asset pack (download on brand.twitch.com); `legal.twitch.com/brand/social-media` | a download; the social icon page answered 404 (and 403 on www.twitch.tv) | which single-colour Glitch versions exist |
| design.gitlab.com | robots.txt redirects to a sign-in page | not needed (the logo is not allowed) |
| Odysee's press kit post, `odysee.com/@OdyseeHelp:b/odyseepresskit:b` | no text without JavaScript | any Odysee logo rule |
| https://www.rum.group/ | robots.txt refuses our agents (recorded 2026-11-29) | not needed (the toolkit was read) |

## What it means for this project

**Certain (from the quotations):**

- Simple Icons' CC0 covers only what Simple Icons owns; every brand keeps its trademark, and Simple
  Icons asks its users to follow each brand's guidelines. The logos must not be described as CC0 or
  AGPL in this repository.
- LinkedIn is not in Simple Icons and will not be: Microsoft's legal team's notice led to its removal,
  and it is on the "Forbidden Brands" list.
- TikTok's developer guidelines require prior written permission for any use of its logo. GitLab's
  trademark guidelines refuse logo use in app screens and social media.
- Bluesky (4.1), GitHub ("social button"), Patreon ("always allowed"), Ko-fi ("spread the word about
  your page"), Discord ("inform people that you are a Discord user"), Twitch (the Glitch "alongside
  your channel name"), LinkedIn (members' "hyperlink to your LinkedIn profile", own files only),
  YouTube (the icon "when it links to a YouTube channel"), Instagram ("point to your presence") and
  Facebook ("drive to your presence") each describe, in their own words, a logo used to link to a
  person's own page.
- Facebook forbids the word "Facebook" beside its logo. Bluesky's colour is #0560FF and Rumble's is
  #84C742, not the values Simple Icons lists. SoundCloud's orange is for black backgrounds only;
  Spotify's green is for black or white only; Liberapay retired white-on-yellow.

**Judgement calls (ours, to accept or reject):**

- That a person's profile link counts as that person's own use (as on a link-in-bio page), so the
  member- and creator-worded permissions above apply even though the app draws the icon.
- That the white tile is the right single rendering rule.
- That Simple Icons copies are an acceptable risk for Meta's three brands and Bluesky until a brand
  objects; and that for LinkedIn the neutral icon is the right default, because there the only route
  is LinkedIn's own file and terms.
- That YouTube's icon can ship on the strength of its written social-icon rule, with the Brand Request
  Form as an optional extra the operator may file.
- That Odysee, with no published rules, gets its icon; and that Kick and Bandcamp, whose pages we may
  not read, get a neutral icon until a person reads them.

**Again: this is not legal advice and nobody who wrote it is a lawyer.** It records what each brand
says about its own logo, as read on 2026-11-29, so that the next time the question comes up the
words and their dates are here to compare.

## What was built from it (2026-11-29, same day)

The operator: "Yes, let's download them. Let's make sure they're all the same size pixel wise." The
19 allowed Simple Icons 16.39.0 files are in `assets/icons/brands/` (`SOURCE.md` beside them: URLs,
checksums, and that each is its owner's trademark, outside the project's licences). Both apps draw
every mark, logo or neutral icon, on one tile from `data/social/sites.json` (`logo_tile`: 36 pixels,
the mark 30 pixels in its middle, on white), with each brand's colour and conditions as data
(`logo`, `logo_withheld`), following the implementation spec above.

**One spec item checked and settled against the logo:** SoundCloud's Simple Icons shape is the
seven-bar Cloudmark (counted in the file: seven bars beside the cloud), which SoundCloud's media kit
allows only from 48 pixels; the six-bar favicon form it gives for 24 to 64 pixels is not in Simple
Icons. A 48-pixel mark for every site would make the logos far more prominent than the words beside
them, which several brands forbid, so SoundCloud's link shows the neutral icon at the 30-pixel tile,
saying so in words (its `min_w` of 48 in the sites file does it), until the tile or the logo changes.
The other minimums are met at 30 pixels and checked on the drawn pixels by the desktop's test
(measured 2026-11-30 on the drawn pixels: Instagram's glyph 30 by 30 against its 29, YouTube's icon
30 by 21 against its 20 high, Spotify's 30 against its 21, Facebook's 30 wide against its 16).
