# The Linux development laptop (2026-12-09)

**Checked against the code 2026-12-16** (after `scripts/install-linux.sh` replaced
`scripts/linux-dev-box-setup.sh` (removed)): the `--dev-box` steps in "Setting the laptop up" against the
script; the sign-in switch against `src/gui/pages/settings/start_at_sign_in.rs`; the next rungs
against [humanityos-linux.md](../design/humanityos-linux.md). Not run from here: the script on a
real laptop, the SSH environment, and the synced memory folder.

**Who reads this:** the operator setting up the laptop, and any session that runs on it (its
environment line says `Platform: linux`) or decides where work runs.

The operator, 2026-12-09: "I have an old laptop with a gtx1080 in it running linux mint ... while
you run my computer comes to a crawl. I was thinking, what if we move your development to the
laptop? ... Then I don't have to pause your work to enjoy time to game with my family."

So the compiles, tests, rigs and game boots move to the laptop. The Windows PC keeps the Claude app,
which drives the laptop over SSH and costs the PC almost nothing, and the games. The same message
asked for the laptop to open straight to HumanityOS once it is switched on: the last section.

Nothing here is needed while development still runs on the Windows PC: every recipe works there as
before.

## Talking to Claude while the work runs on the laptop

Every way below uses the same claude.ai subscription. Facts from Anthropic's Claude Code docs, read
2026-12-09: `code.claude.com/docs/en/desktop.md` (SSH environments), `remote-control.md`,
`desktop-linux.md`, `setup.md`, `memory.md`.

1. **The Claude app on the Windows PC, through an SSH environment (the main way).** In the Code tab:
   new environment, the SSH tab: the host (`humanity-laptop` once the alias below exists, or
   `user@<laptop address>`), the key, and a worktree folder on the laptop (`~/worktrees`). The app
   installs Claude Code on the laptop the first time it connects; every tool the session uses runs
   on the laptop. Two limits in an SSH session: the Browser pane is not there, and the file pane
   only shows files.
2. **The phone, through Remote Control.** On the laptop: `tmux new -s claude`, then `cd ~/Humanity`
   and `claude --remote-control "HumanityOS laptop"`. Follow and steer it at claude.ai/code or in the
   Claude phone app. The session lives as long as its terminal does, which is what tmux is for
   (detach with Ctrl+B then D; `tmux attach -t claude` comes back).
3. **On the laptop itself.** A terminal running `claude`, or the Claude desktop app for Linux (a
   beta, for Debian and Ubuntu based systems; Mint is Ubuntu based but not named as tested).

### The key the Windows PC uses

The Windows PC needs a key the laptop accepts. Creating it is the operator's step (a key is a
credential). In PowerShell on the Windows PC:

```powershell
ssh-keygen -t ed25519 -f $HOME\.ssh\humanity_laptop
```

```powershell
type $HOME\.ssh\humanity_laptop.pub | ssh <user>@<laptop address> "mkdir -p ~/.ssh && cat >> ~/.ssh/authorized_keys && chmod 600 ~/.ssh/authorized_keys"
```

(The second asks for the laptop password once; Windows has no `ssh-copy-id`.) Then add an alias to
`C:\Users\<you>\.ssh\config`, so every tool can say `humanity-laptop`:

```
Host humanity-laptop
  HostName <laptop address>
  User <user>
  IdentityFile ~/.ssh/humanity_laptop
  IdentitiesOnly yes
```

A laptop's address can change when the router restarts; reserving one for it in the router's
settings (DHCP reservation) keeps the alias right.

### Claude's memory moves with it

Claude Code keeps its memory per computer ("Auto memory is machine-local", code.claude.com/docs/en/memory,
read 2026-12-10). HumanityOS keeps the two the same with a **synced folder**
(`docs/design/synced-folders.md`, since 2026-12-10), so sessions on either computer know the same:

1. Sign in to HumanityOS on the laptop as the same person as on the PC (Restore from recovery phrase,
   or Scan the code from my other device).
2. On the PC, Settings > Data > Storage > Synced folders: name it `Claude memory`, folder
   `C:\Users\<you>\.claude\projects\C--Humanity\memory`, then Sync this folder.
3. On the laptop, the same section offers "Claude memory": type
   `/home/<user>/.claude/projects/-home-<user>-Humanity/memory` (the checkout's path with `/` as `-`;
   the install script's --dev-box prints it) and Keep it here. Every file comes over within a minute or two of both
   apps being connected.

Each computer needs HumanityOS open now and then to catch up (the laptop opens it at sign-in). When
both computers change the same memory file before hearing of each other, the later change keeps the
name and the other is kept beside it as `<name>.conflict-<8 hex>.md`: the next session merges it in
and deletes the copy (a line in `MEMORY.md` says so). Without HumanityOS on both, the fallback is a
one-time copy from PowerShell on the PC, after which the laptop's copy is the live one:

```powershell
scp -r $HOME\.claude\projects\C--Humanity\memory humanity-laptop:.claude/projects/-home-<user>-Humanity/
```

### What the laptop does not get

The keys to the two servers stay on the Windows PC. Sessions on the laptop deploy the way every push
does (GitHub Actions; a push needs only the GitHub sign-in), but the `ssh humanity-vps` recipes
(`just status`, `just logs`, the server checks) need a key there. Whether to give the laptop its own
server key, added to the servers' allowed keys, is the operator's call: secrets are his
(CLAUDE.md, standing permissions).

## Setting the laptop up

1. **The graphics driver.** Menu > Administration > Driver Manager, the `nvidia-driver-580` series,
   apply, restart. NVIDIA's 580 series is the last that supports the GTX 10 cards (Pascal): its UNIX
   graphics deprecation schedule says so, and the 590 series dropped them (sources at the end). Newer kernels may eventually need care with a driver series that no longer
   moves; Mint keeps 580 in its sources.
2. **The install script**, in a terminal on the laptop: the one line of the beginner guide
   ([../user/install-linux.md](../user/install-linux.md), Part 6) with `--dev-box` added
   (2026-12-16: one script and one guide for everyone; it replaced the old `scripts/linux-dev-box-setup.sh`):
   ```
   wget -qO install-linux.sh https://united-humanity.us/install-linux.sh && bash install-linux.sh --dev-box
   ```
   It prints what the computer has first (`--check` stops there), then installs the build tools and
   the two libraries the desktop build links (as CI does), turns on the SSH server (and installs
   tmux, for Remote Control below), keeps the laptop awake with the lid closed while it is plugged
   in (Cinnamon's lid setting, and logind's `HandleLidSwitchExternalPower=ignore` for when nobody is
   signed in), installs the released game in the menu, clones
   the repo to `~/Humanity`, installs Rust at the version `rust-toolchain.toml` pins, Node 26 (the
   major `.node-version` pins, BUG-574), the
   GitHub CLI, `just` and Claude Code, builds the build slot, and puts the build-output guard in your
   crontab (every hour, as the PC's Task Scheduler runs it: each worktree's `target/` is 8 to 10 GB
   and nothing else deletes one). It prints the folder for Claude's memory (below), then ends with
   `just doctor`. Everything it prints is also in `~/humanityos-install.log`. Each step skips what is done, so it can
   run again. It never signs in to anything.
3. **The sign-ins it leaves for the operator:** `gh auth login` then `gh auth setup-git`; `claude`
   then `/login`; `git config --global user.name` and `user.email` if git does not know them.
4. **`just doctor`** on the laptop (since 2026-12-16): one line per thing development needs
   (toolchains, sign-ins, the build slot, the disk guard, the graphics driver, downloaded game files,
   Claude's memory), with the fix under each one that is missing. It changes nothing.
5. **On the Windows PC:** the key and alias above, then the SSH environment in the Claude app, then
   the memory's synced folder (above).

## Before the switch

What has to happen before the laptop takes the work over, beyond the setup above (2026-12-15):

1. **Finish or park what runs on the PC.** Every session and agent working on the PC merges or
   parks its work first (`docs/ai/orchestrator.md`, the session-end duties). On 2026-12-15 the PC
   held 257 worktrees. `just local-work` lists what GitHub does not have (`just brief` prints its
   one line as ONLY HERE): named branches, agent branches the landed ledger does not prove merged,
   unpushed commits, stashes, uncommitted files. Most agent branches it lists were squash-merged
   without a ledger line: `just merged-branches backfill --write` proves and records those (slow,
   about 8 s a branch), and what is left after it is real work to merge, park or drop.
2. **Put the parked branches on GitHub.** The laptop clones from GitHub, so a branch that exists only
   on the PC does not exist for it. Parked work lives in `park/*` branches: `git branch --list
   'park/*'` lists them (on 2026-12-15: `park/org-rung-6a` and seven `park/rescued-*`), and
   `git push origin park/<name>` puts one there. Pushing a branch other than `main` deploys and
   builds nothing (every workflow runs on `main` or a `v` tag), but it does make that work
   public, so the operator says yes first.
3. **The downloads, on the laptop.** What the app downloads when asked (the star catalogues, the
   Milky Way glow, the furniture model, garment texture and instrument packs: about 1.4 GB in
   `data/` on the PC) is kept per computer and is not in git. Download them in the laptop's app
   (Settings > Graphics and the update line offer them), or copy those `data/` folders over.
   Without them the laptop's rigs show plain boxes where the PC shows the models.
4. **The PC's release pickup.** `just install-release-pickup` on the PC (one UAC prompt), so it
   takes each release by itself from then on (below, "Delivering to the Windows PC once it no
   longer compiles").

A laptop that stays plugged in all the time wears its battery: if its firmware (BIOS) offers a charge
limit, set one, and a battery that has started to swell must come out.

## What runs where

| Work | Where | Note |
|---|---|---|
| Compiles, lib tests, lints, `just verify`, the relay battery | laptop | The build slot reads Linux memory (MemAvailable) since 2026-11-20 (`docs/design/cross-platform-dev.md`) |
| Rigs, `just launch-bg`, `just verify-runtime`, the MCP game tools | laptop's GTX 1080, Vulkan | Proves boot, world entry and behaviour. A rig's window cannot be hidden on Linux, so it shows on the laptop's screen |
| How a scene looks and frame-time floors | the Windows PC, now and then | The laptop's picture comes from Vulkan on an 8 GB 2016 card, not DirectX 12 on the RTX 4070 he plays on; DXC is Windows only |
| Releases | laptop, with the release skill | The tag's Build Desktop workflow builds the Windows exe on GitHub |
| His Windows exe | the Windows PC, by itself: the hourly release pickup | No compile, never closes his game: below |
| Deploy | a push, GitHub Actions | Unchanged |

The laptop is slower than the PC at compiling (an older laptop processor against the i7-8700K), so
the build slot queues more and parallel waves are narrower; the first lines of the install script say
how much memory and disk it has to work with. Every worktree builds its own `target/` (8 to 10 GB).

### What changes in the machine rules

CLAUDE.md's "one screen, one GPU, his share" rules protect the Windows PC he plays on. On the laptop:

- It is the dev box: rigs boot there without waiting for his games. Still at most ONE booted
  HumanityOS at a time (one 8 GB GPU), and the HumanityOS the laptop opens at sign-in (below) counts:
  a rig that checks behaviour boots in low impact beside it, and one that judges the picture or times
  frames waits for it, as on the PC. Closing it gracefully lets those run (the 2026-10-13 permission
  to close any open HumanityOS window).
- The share guard is a Windows script; a dedicated box does not need it.
- What stays Windows-only (cross-platform-dev.md, "Still Windows-only"): the DXC pair, the hand-off
  search, the build slot's job-object tests. A bug only DirectX 12 shows needs the PC.

### Delivering to the Windows PC once it no longer compiles

While the PC compiled, `just tag` put each release into the copy he launches before it made the
tag. Once the laptop cuts the releases, that copy changes only when something delivers to the PC,
and a delivery that waits for someone to remember it is what left him 174 files behind on
2026-12-12 (operator: "What can we do to prevent this desync from happening?"). So the PC fetches
each release by itself (2026-12-15):

- **The task:** "HumanityOS Release Pickup", installed by `just install-release-pickup` (one UAC
  prompt; `scripts/install-pc-release-pickup.ps1`). Every hour, hidden, it runs
  `node scripts/archive-build.js --from-release --when-idle`.
- **What one run does:** it asks GitHub for the newest release's tag. It stops there, with one line in
  `%LOCALAPPDATA%\HumanityOS\release-pickup.log`, when his copy already is that release or newer
  (a build delivered since), or when a HumanityOS game runs from the checkout (the base service,
  `--background`, does not count). Otherwise it fast-forwards the checkout, so `data/` is at least
  the release's, downloads the tag's `HumanityOS-windows-x64.exe` and archives it as `just deliver`
  archives a local build: `v<version>_HumanityOS.exe`, the taskbar's `HumanityOS.exe`, its build
  stamp. A release whose Build Desktop run has not uploaded the exe yet is taken by a later run.
- **What it never does:** close a program (it waits for the next run instead, and a base service
  running from the old copy keeps going until it next starts), compile, reset a checkout that cannot
  fast-forward, or sign in anywhere: it uses GitHub's public HTTPS, which a hidden task can reach.
- **By hand:** `just deliver-release` does the same at once, and takes a tag as the argument for a
  particular release, older ones included. It closes a running copy first, as `just deliver` does.

The decisions and the two requests are `scripts/lib/release-pickup.js`, tested in
`scripts/tests/release-pickup.test.js`.

On the laptop, `just deliver` works as on Windows (archive-build.js is cross-platform since
2026-12-09): `~/Humanity/v<version>_HumanityOS` and the stable `~/Humanity/HumanityOS`.

## The computer opens to HumanityOS

The operator: "When I first open the laptop after powering it on I want to open to the chat page or
whatever is configured." The first rung is built (2026-12-09):

- **Which page:** Settings > Account > Boot page (it already existed).
- **That it opens at all:** Settings > Account > "When I sign in to this computer", HumanityOS open
  on the Boot page (one switch, "Open HumanityOS when I sign in to this computer", until 2026-12-15,
  when the base service added "in the background" beside it;
  `crates/humanity-core/src/platform/autostart.rs`, `src/gui/pages/settings/start_at_sign_in.rs`).
  It adds the copy of HumanityOS that is running to the computer's own start-up list: on Linux the
  file `~/.config/autostart/humanityos.desktop`, which Mint's Startup Applications lists; on Windows
  the `HumanityOS` value of the per-user Run list, which Task Manager's Startup tab lists; on macOS a
  launch agent. Switching it off there reads as off in HumanityOS. Turn it on from the stable
  `~/Humanity/HumanityOS`, so each delivery is what opens.
- **Full screen:** Settings > Graphics, the window mode.
- **No password at power-on:** Menu > Administration > Login Window > Users, automatic login. The
  catch: whoever opens the lid is then signed in as the operator, and the dev laptop holds his GitHub
  sign-in (a push deploys to the live servers) and his Claude sign-in. HumanityOS's own key stays
  behind its passphrase either way. So on the dev laptop, leave automatic login off: one password
  at power-on, then HumanityOS opens itself.

No web twin: a web page cannot add itself to a computer's start-up list (the browser's own rule), so
the switch is the desktop app's alone.

### The next rungs (planned, not built)

These moved into their own plan on 2026-12-16, [humanityos-linux.md](../design/humanityos-linux.md)
("HumanityOS as the whole screen of a computer"; no distribution of our own). Its step 1 is a
"HumanityOS" session on the sign-in screen, run inside the labwc compositor rather than as an X
session file, with a way back to the normal desktop. Step 2 is an installer image, only when a
deployment needs it and after a legal finding. Step 3 is a compositor of our own. The operator
answered "Not yet" to starting step 1 (2026-12-16), so no rung there starts until he says so.
Before such a session is usable on its own, the app has to cover what a desktop gives: Wi-Fi,
sound, brightness, battery, power off and restart, displays.

## Sources

- NVIDIA, "Unix Graphics Feature Deprecation Schedule" (forum thread kept by NVIDIA):
  https://forums.developer.nvidia.com/t/unix-graphics-feature-deprecation-schedule/60588/13
- GamingOnLinux, July 2025, NVIDIA confirms the upcoming driver is the last for Maxwell, Pascal and
  Volta: https://www.gamingonlinux.com/2025/07/nvidia-confirm-upcoming-driver-will-be-the-last-for-maxwell-pascal-and-volta/
- KitGuru, the 590 series drops Maxwell and Pascal:
  https://www.kitguru.net/components/graphic-cards/joao-silva/nvidia-drops-maxwell-and-pascal-support-with-new-linux-590-branch-drivers/
- Claude Code docs (read 2026-12-09): https://code.claude.com/docs/en/desktop.md,
  https://code.claude.com/docs/en/remote-control.md, https://code.claude.com/docs/en/desktop-linux.md,
  https://code.claude.com/docs/en/setup.md, https://code.claude.com/docs/en/memory.md
