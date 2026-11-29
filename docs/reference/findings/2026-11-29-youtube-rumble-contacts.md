# Where to ask YouTube and Rumble for permission: bring-your-own keys, embedding, live status

**Research date: 29 November 2026.** Every source below was read on that date. Each carries its own
published or last-updated date beside it. Contact routes move more often than terms do: if you read
this later, open the form and the pages named here before sending anything.

**I am not a lawyer. This is a reading of public sources, not legal advice.** Nobody qualified has
reviewed it.

It answers the follow-up questions of the same day's
[`2026-11-29-stream-live-status.md`](2026-11-29-stream-live-status.md): its unknown 4 (may each person
bring their own YouTube API key), unknown 5 (YouTube and a bundled Chromium on Windows) and unknown 6
(Rumble: third-party embedding, the oEmbed endpoint, the Platform API). The Twitch side is
[`2026-11-29-twitch-developer-agreement.md`](2026-11-29-twitch-developer-agreement.md). The letters
built on this finding are drafts for the operator to send:
[`docs/outreach/drafts/2026-11-29-youtube-api-request.md`](../../outreach/drafts/2026-11-29-youtube-api-request.md)
and [`docs/outreach/drafts/2026-11-29-rumble-api-request.md`](../../outreach/drafts/2026-11-29-rumble-api-request.md).
The plan is [`docs/design/stream-live-status.md`](../../design/stream-live-status.md), decisions 2 and 3.

## The question

Who, at YouTube and at Rumble, is the right place to ask in writing whether HumanityOS may do what it
plans (each person or server owner bringing their own YouTube API key; embedding YouTube and Rumble
players in the app and on in-game screens; Rumble's oEmbed endpoint and Platform API), and through what
address or form?

## The short answer

- **YouTube: the "YouTube API Services - Audit and Quota Extension Form",
  https://support.google.com/youtube/contact/yt_api_form.** YouTube's own compliance guide sends anyone
  "unsure whether your service is allowed" to this form, and the Developer Policies send every request for
  "prior written approval" there (YC-1, YC-2). There is no policy email address. The catch: the form is
  built for audits, so it asks for a Google Cloud project number, a legal name and address, a privacy
  policy address, and a tick that says "I have read and agree to the Terms of Service" (YC-4). **Asking
  in writing through the official route therefore means first creating a Google Cloud project and
  accepting YouTube's API terms, as an individual.** The questions go in its free-text field, "Describe
  your organization's work as it relates to YouTube", which holds 100 to 5,000 characters (YC-4); the
  draft is written to fit.
- **Rumble publishes no developer, partnership or permissions contact on any page we could read.** Its
  Terms require "prior written permission" but say nowhere where to ask (RC-1). The addresses it does
  publish, in order of fit:
  1. **support@rumble.com**, which Rumble's investor FAQ gives "For Rumble tech support" (RC-3). The
     best first address for a permission request; the draft is written for it.
  2. **Rumble Legal**, by the email address printed at the bottom of https://rumble.com/s/privacy
     (shown to a person in a browser, hidden from automated readers, RC-2) or by post to Rumble, 444
     Gulf of Mexico Drive, Longboat Key, Florida 34228, United States (RC-2). The second step if support
     does not answer, since the permission the Terms ask for is a legal grant.
  3. **Rumble's corporate site, https://www.rum.group/** (the "About Us" link in rumble.com's footer),
     which may list a business-development contact. Its `robots.txt` refuses Anthropic's agents by name,
     so it was not read; **a person should open it by hand** (RC-5). **Opened by the operator,
     2026-11-29**, from his own screenshots of the page (not read by an agent): "RUM Group Inc.", a
     holding company for Quake AI and Rumble, with Careers, Blog and Investors links and no contact
     form; its footer reads "Copyright © 2026 RUM Group Inc. All Rights Reserved.", then "444 Gulf of
     Mexico Drive", "Longboat Key, FL 34228, USA" and "support@rumble.com". It lists no business,
     partnership or developer contact, so support@rumble.com (step 1) is the right first address.
  4. Not these: dmca@rumble.com is for copyright notices only (RC-4); the Platform API's documentation at
     player.rumble.com could not be reached at all (RC-6).

## How this was researched

Primary sources only: Google's developer pages and the YouTube help-center form itself; Rumble's
Terms, Privacy Policy, help center, investor FAQ and home page. Before reading any page of a site, that
site's `/robots.txt` was read first, in its own step. Pages were downloaded whole and reduced to text,
and every quotation was checked by a script against the downloaded page, so quotations are exact except
that line breaks and runs of spaces are shown as one space. rumble.support asks for five seconds between
requests (`Crawl-delay: 5`); its pages were fetched six seconds apart. No form was submitted, nothing was
signed up for, and no cookie banner was accepted.

Where Rumble hides an email address from automated readers (it wraps each one in an obfuscated element
that a browser decodes for a person), the address was **not** decoded: that is a deliberate measure
against harvesting, so this finding names the page and leaves the reading to a person.

## robots.txt, as read on 29 November 2026

- **developers.google.com**: `User-agent: *`; disallows only `/*?*authuser=` and `/youtube/partner/`.
  Seven pages read.
- **support.google.com**: `User-Agent: *`; disallows `/*/search`, `/*/apis`, `/*/api`, the search
  scripts and `/*/forum-attachment`. The form's address, `/youtube/contact/yt_api_form`, contains none of
  these, so it was read.
- **www.youtube.com**: for `User-agent: *` disallows `/api/`, `/feeds/videos.xml`, `/t/terms`,
  `/youtubei/` and others. Nothing on www.youtube.com was read except `robots.txt`.
- **issuetracker.google.com**: no `robots.txt` (HTTP 404). Not read; named as a route only.
- **rumble.com**: for `User-agent: *` disallows `/l/`, `/api/` and `/premium/` (except the bare page).
  `/s/terms`, `/s/privacy` and the home page were read.
- **rumble.support**: `User-Agent: *`, `Allow: /`, `Crawl-delay: 5`. Three pages read, six seconds apart.
- **investors.rumble.com**: `User-agent: *`, `Disallow: /wp-*/`. The FAQ was read.
- **corp.rumble.com**: answers with a permanent redirect to `https://www.rum.group/`.
- **www.rum.group**: a plain download failed at the TLS handshake on this machine; read through a web
  fetch tool, its `robots.txt` allows all agents by default but gives `Disallow: /` to about thirty named
  crawlers, among them `ClaudeBot`, `anthropic-ai` and `Claude-Web`, and carries a content signal
  forbidding AI training. **Treated as refusing automated reading by this agent; nothing else there was
  fetched.**
- **player.rumble.com**: `robots.txt` answered HTTP 421 (misdirected request), as it did on 6 and 29
  November, so its rules are unknown and nothing on that host was fetched.
- **go.rumble.com** and **studio.rumble.com**: no `robots.txt` (HTTP 404). Not needed.
- **ads.rumble.com**: `User-agent: *`, `Disallow: /api/`. Not needed (advertising only).

---

## Findings: YouTube

- **YC-1. YouTube's own guide: if unsure whether a service is allowed, apply through the audit form and
  say so.** https://developers.google.com/youtube/terms/developer-policies-guide ("Complying with
  YouTube's Developer Policies", Last updated 2026-09-14): "If, after reviewing this article and the
  policies linked to above, you're unsure whether your service is allowed, please apply for an API
  Compliance Audit" and "include a clear summary that mentions any end users in the audit form." The
  link is https://support.google.com/youtube/contact/yt_api_form.
- **YC-2. The Developer Policies send requests for written approval, and reports, to the same form.**
  https://developers.google.com/youtube/terms/developer-policies (Last updated 2026-11-06), Branding,
  Prohibited Actions: "For specific policies in the following list that require YouTube's prior written
  approval, you can request that approval at this form." Look and feel: "You can request that approval at
  this form." Reporting noncompliance: "you may contact the YouTube API Services team to escalate the
  issue using this form." Each "this form" links to `yt_api_form`. Contact Information: "YouTube's
  primary means of contacting you about your API Project or API Client is the email address that is
  associated with the Google Account that you use to log in to the Google Developers Console."
- **YC-3. The audit page names the form and who answers it.**
  https://developers.google.com/youtube/data/guides/quota_and_compliance_audits (Last updated
  2026-11-23; `/youtube/v3/guides/...` redirects here): "To begin an audit of your project, fill out and
  submit the YouTube API Services - Audit and Quota Extension Form" and "A member of YouTube's API
  Services team will contact you as soon as possible." The other forms on that page are for appeals
  (`yt_api_appeals`), periodic audits (the same `yt_api_form`) and changes of control
  (`yt_api_change_of_control_form`); none is a general question form.
- **YC-4. What the form asks for, and what submitting it accepts.**
  https://support.google.com/youtube/contact/yt_api_form (no date shown), headed "Audit and Quota
  Extension Form": "This form collects information about your business, your API Client(s), and how you
  use YouTube API Services." Its request types are only "Complete a compliance audit to request for
  additional quota" and "Complete a compliance audit to keep current quota (requested to complete
  re-audit)"; the quota section offers "No change / Default quota (10k quota points)". It asks whether
  you apply as an organization or "As an individual user", for "Your Full Legal Name", for the
  organization's legal name ("If applying as an individual please write “self”."), a website, a legal
  address, a category and size, contact names and emails, a "Privacy Policy URL", the API Client's
  name ("Note: Your app name must NOT contain the word 'YouTube' unless you have prior written approval
  from YouTube."), whether it is public, a demo account or "an end-to-end screencast link", and at least
  one "Google Cloud Project Number". The free-text field is "Describe your organization's work as it
  relates to YouTube", "Explain the value you provide to your users. (Max 5000 characters)", "Minimum
  100 characters required." Its use-case list includes "Websites & Mobile Apps", "For embedding YouTube
  video content within news sites, blogs, or third-party applications (e.g., Shazam, Flipboard)." Section
  7's required ticks include "YouTube API Services Terms of Service: I have read and agree to the Terms
  of Service." and "I consent to Google processing this information (including via automated/LLM-based
  systems) to evaluate compliance and process requests."
- **YC-5. Accepting YouTube's terms as an individual is possible; YouTube may then name you.**
  https://developers.google.com/youtube/terms/api-services-terms-of-service (Last updated 2026-11-06),
  3.3: "If you are using the YouTube API Services on behalf of someone else (such as your employer), you
  represent and warrant that you have authority to bind that person or entity to the Agreement". 13
  (Publicity): "YouTube may use your company or organization name (or personal name if an individual),
  product names or logos in presentations, marketing materials". 25.6, for formal notices only: "All
  notices to YouTube must be in the English language, in writing, and sent to our corporate headquarters
  address listed on our website via first class or air mail or overnight courier, and are deemed given
  upon receipt."
- **YC-6. The only other published channel is a public bug tracker.**
  https://developers.google.com/youtube/resources (Last updated 2026-11-03), "Support and updates":
  "Issue Tracker: Search open issues, feature requests, and bug reports for YouTube APIs", at
  https://issuetracker.google.com/issues?q=componentid:186600. Its
  entries are public and it is for bugs and features, not policy answers. No email address for policy
  questions appears on any Google page read.
- **YC-7. The rules the questions are about (quoted so the letter can cite them).**
  Developer Policies, III.D: you must not "embed your API Credentials in open source projects"; "you
  must create exactly one (1) API Project for that API Client". Compliance guide (YC-1's page): "You
  can't create multiple apps/sites or create multiple Google Cloud projects for use across multiple
  apps/sites to artificially acquire more API quota" (the page calls this sharding), and "It is acceptable
  to have a separate API Project for each different use case of your API service." Whether many
  independent operators, each with their own project running the same open-source code, are many API
  Clients or one sharded one, no page says: that is the question to ask.
- **YC-8. The embedding rules the questions are about.**
  https://developers.google.com/youtube/terms/required-minimum-functionality (Last updated 2026-11-06):
  for an app not on a store, "use the app ID that is registered with the operating system during app
  install"; the representative app-ID examples name Android, Apple platforms, Samsung Tizen and three
  Linux families, and no Windows form. The same page: "use one of the OS-provided WebView types when
  available", with examples for Android and Apple platforms only; and "Embedded players must have a
  viewport that is at least 200px by 200px." The overlay and one-autoplaying-player rules are YT-14 of
  the stream finding. The project's Android package is `us.united_humanity.humanityos`
  (`android/AndroidManifest.xml`), which the draft offers as the app ID for the desktop builds too.

## Findings: Rumble

- **RC-1. The Terms require written permission and name no address for asking (a negative finding).**
  https://rumble.com/s/terms ("Last modified September 1, 2026"): "You are prohibited from employing any
  form of automated software to interact with or access the Rumble Site, including but not limited to
  programming scripts, bots, or any other automated means, without the prior written permission of
  Rumble." The Terms' email addresses are hidden from automated readers and labelled, as the page's text
  shows them, "our email" (the copyright agent), "moderation email" and "rumble billing email"; none is
  for permissions. Its only street address is the copyright agent's: "Rumble Canada Inc.", "218 Adelaide
  Street West, Suite 400", Toronto.
- **RC-2. Rumble Legal: an email shown to people at the foot of the Privacy Policy, and a postal
  address.** https://rumble.com/s/privacy ("Date Last Updated: Jun 19, 2026"), contact section: "Please
  include “Privacy” in the subject line of your enquiry so that we may route your communication to the
  appropriate party." Then "By email :" with the address hidden from automated readers and labelled
  "Legal email", and "By post :" "Rumble", "444 Gulf of Mexico Drive", "Attn: Rumble Legal – Privacy
  Policy", "Longboat Key, Florida 34228", "United States". The address is published for privacy matters;
  using it for a permission request is a judgement (below).
- **RC-3. support@rumble.com is Rumble's published technical-support address.**
  https://investors.rumble.com/resources/faq/ (no date shown): "For technical assistance, contact:
  support@rumble.com" and "For Rumble tech support, please contact support@rumble.com". The same page
  gives investors@rumble.com for investor questions only.
- **RC-4. dmca@rumble.com is for copyright notices only (a negative finding for our purpose).**
  https://rumble.support/help/who-do-i-contact-when-i-have-legal-issues-or-someone-stole-my-video ("Last
  updated on 05 May, 2026"), despite its address, is headed "Procedure for Making Claims of Copyright
  Infringement": "you must send a written notice to our designated agent via email at dmca@rumble.com".
- **RC-5. rumble.com's footer links to no developer or contact page; "About Us" leads to a site that
  refuses Anthropic's agents.** The home page https://rumble.com/ (read 29 November 2026) lists under
  Company: FAQ (rumble.support), Our Apps, Store, About Us (`//www.rum.group`), Careers, Advertising
  (ads.rumble.com) and Cloud; under Legal: Terms & Conditions, Accessibility, Privacy Policy, Copyright /
  DMCA, Take it Down Act and Bug Bounty. (The footer is built from a data block in the page's script,
  so it is described here rather than quoted.) `corp.rumble.com` redirects to the same `www.rum.group`,
  whose `robots.txt` disallows `ClaudeBot`, `anthropic-ai` and `Claude-Web` (robots section above).
  rumble.support's home page lists help categories and no contact form.
- **RC-6. The Platform API's documentation is still unreachable.**
  `https://player.rumble.com/developers/Rumble-Platform-API.html`: the host's `robots.txt` answered HTTP
  421, so the page was not fetched. A search engine's summary of that page said its key comes from "your
  Rumble contact", which, if accurate, means keys are handed out by a person at Rumble rather than through
  a sign-up page. That is a lead, not a finding: the page itself was not read.
- **RC-7. Rumble's own article on the Live Stream API, re-read today, is unchanged.**
  https://rumble.support/en/help/how-to-use-rumble-s-live-stream-api ("Last updated on 20 Nov, 2025"):
  "For now, you have full reign on using and implementing the Rumble Live Stream API however you want!";
  "The API URL includes your user UI as well as your live stream key."; "Only share these URLs with
  trusted third parties". (RU-1 and RU-3 of the stream finding.)

## Where sources disagree

1. **YouTube's form is for audits; YouTube's policies use it for every question.** The form offers only
   two audit request types (YC-4), while the guide and the policies send anyone unsure, and every request
   for written approval, to it (YC-1, YC-2). A judgement: choose "Complete a compliance audit to request
   for additional quota", select "No change / Default quota (10k quota points)", and put the questions in
   the free-text field, which is what the guide's "include a clear summary" asks for.
2. **Rumble's legal address is published for privacy.** The only legal contact (RC-2) asks for "Privacy"
   in the subject line. A permission request is not a privacy matter, so it goes to support first (RC-3)
   and to Legal only as a second step, with a subject line that says what it is.

## What is still unknown, and what would settle it

1. **Will YouTube answer policy questions sent through the audit form from a project with no API traffic?**
   **Settles it:** sending it (free; the form says a team member "will contact you as soon as possible";
   expect weeks).
2. **Is a demo account or a screencast required for an app with no sign-up?** The form asks for one or
   the other (YC-4). **Settles it:** the form's own validation when filled in; a short screencast of the
   profile's "I'm live" and a link to the public web app is the safe answer.
3. **Does Rumble have a developer or partnerships contact?** None on any page read. **Settles it:** a
   person opening https://www.rum.group/ in a browser, and the reply to the support letter.
4. **What does the Platform API offer, and who issues keys?** **Settles it:** a person opening
   `https://player.rumble.com/developers/Rumble-Platform-API.html` in a browser (it may load for a
   browser even though it refused automated requests), and Rumble's reply to question 4 of the letter.
5. **What is the Legal email address at the foot of rumble.com/s/privacy?** Deliberately not decoded.
   **Settles it:** a person opening the page in a browser.

## Sources you could not reach

- **https://www.rum.group/** (Rumble's corporate site, the footer's "About Us" and the target of
  corp.rumble.com): its `robots.txt` disallows Anthropic's agents. Hoped for: a business-development,
  partnerships or press contact.
- **https://player.rumble.com/developers/Rumble-Platform-API.html** and its methods page: HTTP 421, with
  the host's `robots.txt` also 421. Hoped for: what the Platform API returns, whether it reports live
  status, and how keys are issued.
- **The Rumble addresses hidden from automated readers** (RC-1, RC-2): not decoded on purpose.
- **https://www.youtube.com/t/terms**: disallowed by `robots.txt` (as on the stream finding's day).
  Not needed for the contact question.
- **https://issuetracker.google.com/**: not read; it is a public bug tracker, not a policy channel (YC-6).

## What it means for this project

### Certain (from the sources above)

- **YouTube's written answer comes through one form, `yt_api_form`** (YC-1 to YC-3).
- **Using that form means accepting the YouTube API Services Terms of Service and owning a Google Cloud
  project**, and the person who submits it is named by legal name and address (YC-4, YC-5). There is
  no published email channel for policy questions (YC-6).
- **The free-text field holds at most 5,000 characters** (YC-4).
- **The questions are real gaps in YouTube's pages**: whether bring-your-own keys across many
  independent operators is allowed (YC-7), what app ID a Windows build not from a store sends, and whether
  a bundled Chromium is acceptable where an OS web view exists (YC-8).
- **Rumble publishes no permissions contact**; support@rumble.com (RC-3) and Rumble Legal (RC-2) are the
  addresses on pages that could be read.
- **dmca@rumble.com is the wrong address** for this (RC-4).

### Judgement calls (the author's opinion; a reader may weigh the same sources differently)

- **Send the YouTube form only when the operator is content to accept YouTube's API terms as an
  individual.** Those are the same terms any later server key (rung 4) would accept, so it brings forward
  a commitment the project expects to make anyway; it is still his to make. Choose "As an individual user",
  "self", the category "Social Media and Community Platforms", and the use case "Websites & Mobile Apps"
  (plus "Others" for live status), and "No change / Default quota".
- **Write to Rumble support first, from a project email address, with a subject line that says it is a
  permission request.** If there is no reply in about three weeks, send the same letter to the Legal
  email at the foot of rumble.com/s/privacy with the subject "Permission request (not a privacy matter)",
  or by post to Rumble Legal at the Longboat Key address. Look at www.rum.group by hand before sending, in
  case it names a business-development contact, which would be better than either.
- **Keep the replies.** A written "yes" from Rumble is the "prior written permission" its Terms require
  (RC-1); a written YouTube answer settles the stream finding's unknowns 4 and 5. Either reply belongs in
  a new dated finding that quotes it.

**I am not a lawyer, and none of this is legal advice.** It is a dated record of where we looked, so that
when the letters are answered, or the routes move, a reader can see what was true on this day.
