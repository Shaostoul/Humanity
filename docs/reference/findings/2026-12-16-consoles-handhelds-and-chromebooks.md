# Steam Deck, Xbox, PlayStation 5, Nintendo Switch and Chromebooks: what HumanityOS can run on, and why not

**Researched 16 December 2026, 06:47 to 07:02 UTC** (the evening of 15 December, Pacific time).
Console and ChromeOS rules change often: check each source's own date before relying on this.

**This is a reading of public sources by an AI working on the project. It is not legal advice, and
nobody who wrote it is a lawyer.** It records facts and decides nothing for the project.

It closes the gap the 2026-11-14 finding left open ("Not researched in this finding"):
[`2026-11-14-app-distribution-costs.md`](2026-11-14-app-distribution-costs.md), which still covers
iPhone and iPad. The plan these facts feed: [`docs/design/platforms.md`](../../design/platforms.md).

## The question

The operator: "Do we have a guide for each device? Windows, linux, phone, maybe even steam deck,
xbox, etc?" So: on a Steam Deck, an Xbox, a PS5, a Switch and a Chromebook, which of our builds
(Linux x64, Windows, Android APK, the website) works, and is each limit a law, a patent or a
platform holder's rule?

## Short answer

- **Steam Deck and other AMD SteamOS devices: the Linux download should run** from Desktop Mode
  and can be added to Game Mode; the OS image is read-only, the user's disk space is not. Unchecked:
  SteamOS's glibc against our 2.35 floor. Steam Frame (ARM64) needs FEX translation.
- **A Steam listing** costs 100 USD per product plus identity, tax and bank checks; Valve calls
  copyleft licences "problematic" beside its SDK and bars crypto-exchange apps.
- **Xbox: no route for our download.** Developer Mode runs your own UWP builds on up to three
  consoles, for testing. Edge exists, without downloads; its WebGPU support is not stated.
- **PS5: no route found.** Sign-up asks where your company or institution is registered.
- **Switch: Nintendo's NDA programme only** (individuals may apply); Switch 2 access is closed.
- **Chromebook: the Linux download runs on Intel/AMD models, without the GPU**; not on ARM models.
  The APK installs over ADB without developer mode; Chrome has WebGPU there.
- **Every limit found is a platform holder's rule or design.** No source names a law or a patent.

## How this was read

Each site's robots.txt was read first, in a separate step; pages were saved with a plain script
user agent and every quotation checked by script against the saved text. Script-drawn pages
(support.xbox.com, partners.playstation.net) were read as rendered text in a browser pane.
"(fragment)" marks words cut from a longer sentence; every quotation from a source is under 15 words.

## 1. Steam Deck and SteamOS

Sources: Steam Deck and Steam Machine Desktop FAQ,
https://help.steampowered.com/en/faqs/view/671A-4453-E8D2-323C (revised 2026-07-09); SteamOS
Installation and Repair, https://help.steampowered.com/en/faqs/view/65B4-2AA3-5F37-4227 (revised
2026-09-23); https://store.steampowered.com/steamos and https://www.steamdeck.com/en/tech (undated);
Steamworks documentation, undated: /doc/steamhardware/steamdeck/faq (a 2021 pre-launch Q&A),
/doc/steamhardware/recommendations, /doc/steamhardware/steamframe/compatibility, all under
https://partner.steamgames.com.

- Desktop: "From the STEAM menu, select Power, then Switch to Desktop"; it is "KDE Plasma" on
  "SteamOS 3 (Arch-based)".
- Read-only: the 2021 Q&A answers "Yes": "By default the OS updates will be distributed as a whole
  OS image". The FAQ: flatpaks go "onto the writeable portion of your drive" (fragment), while
  "anything you install outside of flatpak (via pacman for instance) may be wiped" (fragment).
  `sudo steamos-readonly disable` unlocks it, after setting a password: "The default deck or machine
  user is shipped with no password."
- Outside programs: "you can install new software or content as you wish" (SteamOS page). To reach
  Game Mode: "click ‘add a Non-Steam game’, then find the application you installed in the list"
  (fragment). A tar.gz run from the home folder is not mentioned by name.
- Graphics: "GPU: 8 RDNA 2 CUs" (AMD); "We recommend targeting Vulkan as your primary graphics
  API". The driver's name is not stated.
- Other devices: the store page names those "officially 'Powered by SteamOS'" as Steam Deck, Steam
  Machine and Legion Go S; the newer support article adds Steam Frame, and lists in beta the Legion
  Go, ROG Ally, ROG Ally X and "Other AMD powered handhelds".
- Steam Frame: "Steam Frame natively runs a Snapdragon 8 Gen 3 (Arm64) chip on SteamOS"
  (fragment), with "x86 (32-bit and 64-bit) via FEX" and Android APKs through Lepton.

**Publishing on Steam (facts only).** Sources: https://partner.steamgames.com/steamdirect,
/doc/gettingstarted/onboarding, /doc/sdk/uploading/distributing_opensource (undated).

- "pay a $100.00 fee for each product you wish to distribute on Steam" (fragment), recouped
  "after your product has at least $1,000.00 Adjusted Gross Revenue" (fragment); bank, tax and
  identity checks of 15 to 30 days, then a 21-day wait.
- Games first: "Non-game software may be accepted for distribution if it fits" (fragment) one of
  eight categories. Barred: "Applications built on blockchain technology that issue or allow
  exchange of cryptocurrencies or NFTs."
- "The Steamworks SDK is incompatible with some open source licenses"; "any license that has a
  so-called “copyleft” element will be problematic" (fragment) when combined with the SDK, unless
  "the author of the code that is GPL-licensed has given the permission" (fragment). Valve reviews
  nothing: "If in doubt, consult a lawyer".

## 2. Xbox (Series X|S, One)

Sources, all learn.microsoft.com: Xbox Developer Mode activation,
/en-us/previous-versions/windows/uwp/xbox-apps/devkit-activation (updated 2024-10-30); Xbox One
Developer Mode Activation Program, /en-us/legal/windows/agreements/xbox-one-developer-mode-activation
(updated 2021-12-23); UWP-on-Xbox FAQ, /en-us/windows/uwp/xbox-apps/frequently-asked-questions
(updated 2026-01-14); System resources, /en-us/previous-versions/windows/uwp/xbox-apps/system-resource-allocation
(updated 2024-10-30). Also https://developer.microsoft.com/en-US/games/partner (where
xbox.com/developers/id redirects; undated) and How to use Microsoft Edge on XBOX,
https://support.xbox.com/en-US/help/hardware-network/console/use-microsoft-edge-on-xbox (undated).

- Developer Mode: "Developer Mode can be enabled on any retail Xbox console" with a Partner Center
  account (free since 2026; ID and selfie, per the 2026-11-14 finding). In it "you cannot play
  retail games or run retail apps" (fragment). The agreement: "to test development of applications
  for the Xbox One" (fragment), "limited to three Xbox One consoles at any one time".
- What runs: every Developer Mode page read is about UWP; a Win32 .exe is not mentioned. Apps on
  Series X|S get "DirectX 11 and DirectX 12 with Hardware Feature Level 11.0", 1 GB of memory and a
  45% share of the GPU.
- Publishing: "UWP based games are no longer accepted in the Xbox Store." ID@Xbox's public "three
  hard requirements": 18 or older, "you need to sign an NDA", and "you must be in a country with
  which Microsoft can do business". Its other answers load by script and could not be read.
- Edge: "Browse the web right from your XBOX console." But "Some features that exist on other
  versions of Edge (like downloads or browser extensions)" (fragment) are unsupported. **WebGPU,
  WebGL 2 and installing web apps: not stated.**
- The Xbox-branded handhelds are Windows PCs: the ROG Xbox Ally has "the full flexibility of Windows
  11 underneath" (fragment; ASUS guide, rog.asus.com, 15 October 2025). Our Windows download is
  untested there.

## 3. PlayStation 5

Sources: https://partners.playstation.net/ and https://register.playstation.net/ (undated);
https://www.playstation.com/en-us/support/account/ps5-parental-controls-spending-limits/ (undated).

- The programme offers to "Self-Publish on PlayStation Store", "From the smallest indies to the
  biggest global development studios" (fragment).
- Sign-up step one: "Where is your company or institution registered?", with help text "Select the
  country or region where your company is legally registered." Whether individuals qualify, fees
  and NDAs: not stated on readable pages (the form was not filled in).
- Browser: no page read describes one on PS5. Its parental controls list "Web Browsing" (the PS4's
  say "Use of Internet Browser"), unexplained.

## 4. Nintendo Switch and Switch 2

Sources: https://developer.nintendo.com/, /faq and /the-process (undated); its notices
/web/development/home/development-for-nintendo-platforms (2021-03-25) and
/web/development/home/developing-for-switch2 (2025-01-16).

- Open "even if you are an individual and do not represent a company" (fragment), adults only.
- "Registering for the portal and downloading the tools is completely free." "All that is left is
  the cost of acquiring development hardware" (fragment).
- You "accept the Non-Disclosure Agreement and Terms of Service" (fragment); "Access to Nintendo
  Switch information requires a separate application after registration."
- Switch 2: "not accepting requests for access to the development environment for Nintendo Switch
  2" (fragment), unchanged on 16 December 2026.
- Browser: **not researched** (see unreachable sources).

## 5. ChromeOS (Chromebooks)

Sources: Set up Linux on your Chromebook, https://support.google.com/chromebook/answer/9145439
(undated); https://www.chromium.org/chromium-os/chrome-os-systems-supporting-linux/ (2026-12-10);
https://developers.google.com/chromeos/app-development/develop/news and /linux-on-chromeos-deep-dive
(2026-03-26), /linux-on-chromeos-faq (2025-12-18);
https://developer.android.com/develop/devices/chromeos/learn/development-environment (2026-02-26);
https://chromeos.dev/en/android-environment/deploying-apps (2026-10-16);
https://developer.chrome.com/blog/webgpu-release (2023-04-06).

- "Linux is off by default. You can turn it on any time from Settings." It is "a Debian
  environment" with "the APT package manager" (fragments). At work or school "you might not be able
  to use Linux" (fragment). "There is no need to enable developer mode".
- "Unless otherwise specified, all devices launched in 2019 and later support Linux on ChromeOS."
- **No GPU:** "Hardware acceleration isn't yet supported, including GPU and video decode." The deep
  dive promises "Unaccelerated graphics." From M147 the new Baguette design is the default, and
  graphics acceleration is "no longer supported": "they won't be fixed if broken" (fragments). No
  page lists devices with Linux GPU, Vulkan or OpenGL acceleration.
- Architecture: x86_64 means code "compiled for Intel/AMD"; there is "no integrated support for
  running e.g. ARM code on an Intel system, or vice-versa" (fragments).
- APKs: "since Chrome 81, developers can keep their devices out of developer mode" (fragment):
  turn on Linux, "Enable ADB debugging", then `adb install`. "This feature is available on
  Chromebooks launched after 2020." Managed devices cannot enable it. Opening an APK from Files:
  not stated.
- Website: WebGPU is "available in Chrome 113 on ChromeOS devices with Vulkan support" (fragment).

## What is still unknown, and what would settle it

- SteamOS's glibc against our 2.35 floor: `ldd --version` in Desktop Mode on a Deck (free).
- Our build on Steam Frame through FEX; our build on a GPU-less Chromebook Linux (software
  rendering or failure); Edge's WebGPU and WebGL 2 on Xbox: each settled by one test on the device.
- Whether Valve would list HumanityOS (a game with tools, AGPL, a Solana wallet): Valve, after
  onboarding (100 USD), or a lawyer for the copyleft question.
- Whether Developer Mode runs a Win32 program: Microsoft, through ID@Xbox's partner documents.
- PlayStation Partners' terms for individuals, a PS5 browser, the Switch's browser: a person reads
  Sony's and Nintendo's pages in a browser.

## Sources that could not be reached

- nintendo.com and en-americas-support.nintendo.com: robots.txt disallows ClaudeBot and
  Claude-Web. Hoped for: whether the Switch has a web browser.
- help.playstation.net: robots.txt disallows all agents. Hoped for: the Partners FAQ and terms.
- manuals.playstation.net: robots.txt answered "Access Denied". Hoped for: the PS5 user's guide.
- developer.microsoft.com/en-us/games/partner/faq: "cannot be found"; the other ID@Xbox answers'
  script source was not located.
- The Edge on Xbox article in Microsoft's Edge learning center now redirects to Edge's main page.
- developer.nintendo.com has no robots.txt (it redirects to a login page); only its public pages
  were read.

## What it means for HumanityOS

### Certain (stated by the sources)

- Running our Linux build on a Steam Deck needs no permission from Valve; Steam Frame and ARM
  Chromebooks cannot run it natively; Chromebooks run it without the GPU.
- Xbox runs our program only in Developer Mode (UWP, testing); PS5 and Switch need a partnership.
- Each limit is a **platform holder's rule** or design, which can change; none is a law or a patent.

### Judgement calls (the project's own reading)

- A Steam Deck guide is the cheapest: the same Linux download plus Valve's own steps, once the
  glibc check passes.
- On Xbox the website in Edge looks like the only near-term route; a native build would be a
  separate UWP product.
- For PS5 and Switch a guide can only say "not available", naming the platform holder's rule.
- On Chromebooks the website probably serves people better than a Linux build drawn without the
  GPU; the ADB route suits developers, not most people.
- Whether the Solana wallet falls under Valve's blockchain line is Valve's reading to make.

**Again: this is a reading of public sources by an AI, not legal advice, and nobody who wrote it is
a lawyer.**
