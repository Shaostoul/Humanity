# The Linux development laptop (2026-12-09)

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
   the setup script prints it) and Keep it here. Every file comes over within a minute or two of both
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
2. **The setup script**, in a terminal on the laptop:
   ```
   curl -fsSLO https://raw.githubusercontent.com/Shaostoul/Humanity/main/scripts/linux-dev-box-setup.sh
   bash linux-dev-box-setup.sh
   ```
   It prints what the computer has first (`--check` stops there), then installs the build tools,
   the two libraries the desktop build links and the Chinese, Japanese and Korean font the lib
   tests draw with (as CI does), turns on the SSH server, keeps the laptop
   awake with the lid closed while it is plugged in, clones the repo to `~/Humanity`, installs Rust
   at the version `rust-toolchain.toml` pins, Node 24, the GitHub CLI, `just` and Claude Code, and
   builds the build slot. Each step skips what is done, so it can run again. It never signs in to
   anything.
3. **The sign-ins it leaves for the operator:** `gh auth login` then `gh auth setup-git`; `claude`
   then `/login`; `git config --global user.name` and `user.email` if git does not know them.
4. **On the Windows PC:** the key and alias above, then the SSH environment in the Claude app, then
   the memory's synced folder (above).

A laptop that stays plugged in all the time wears its battery: if its firmware (BIOS) offers a charge
limit, set one, and a battery that has started to swell must come out.

## What runs where

| Work | Where | Note |
|---|---|---|
| Compiles, lib tests, lints, `just verify`, the relay battery | laptop | The build slot reads Linux memory (MemAvailable) since 2026-11-20 (`docs/design/cross-platform-dev.md`) |
| Rigs, `just launch-bg`, `just verify-runtime`, the MCP game tools | laptop's GTX 1080, Vulkan | Proves boot, world entry and behaviour. A rig's window cannot be hidden on Linux, so it shows on the laptop's screen |
| How a scene looks and frame-time floors | the Windows PC, now and then | The laptop's picture comes from Vulkan on an 8 GB 2016 card, not DirectX 12 on the RTX 4070 he plays on; DXC is Windows only |
| Releases | laptop, with the release skill | The tag's Build Desktop workflow builds the Windows exe on GitHub |
| His Windows exe | the Windows PC: `just deliver-release` | No compile: below |
| Deploy | a push, GitHub Actions | Unchanged |

The laptop is slower than the PC at compiling (an older laptop processor against the i7-8700K), so
the build slot queues more and parallel waves are narrower; the first lines of the setup script say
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

`just deliver-release` (on the PC) fast-forwards the checkout, so `data/` is at least the release's,
downloads the newest release's `HumanityOS-windows-x64.exe` with `gh` (a tag as the argument picks
another), and archives it exactly as `just deliver` archives a local build: `v<version>_HumanityOS.exe`,
the taskbar's `HumanityOS.exe`, its build stamp. It says so when the tag's Build Desktop run has not
uploaded the exe yet, and it never resets a checkout that cannot fast-forward. The operator runs it,
or asks a local Windows session in the Claude app to; it is a download, not a compile.

On the laptop, `just deliver` works as on Windows (archive-build.js is cross-platform since
2026-12-09): `~/Humanity/v<version>_HumanityOS` and the stable `~/Humanity/HumanityOS`.

## The computer opens to HumanityOS

The operator: "When I first open the laptop after powering it on I want to open to the chat page or
whatever is configured." The first rung is built (2026-12-09):

- **Which page:** Settings > Account > Boot page (it already existed).
- **That it opens at all:** Settings > Account > "Open HumanityOS when I sign in to this computer"
  (`crates/humanity-core/src/platform/autostart.rs`, `src/gui/pages/settings/start_at_sign_in.rs`).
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

### The next rungs (planned, not built, not yet on the public roadmap)

2. **A HumanityOS session on the login screen:** a choice beside Cinnamon that runs only HumanityOS,
   full screen, with no desktop behind it (an X session file in `/usr/share/xsessions`). Before it is
   usable on its own, the app has to cover what a desktop gives: Wi-Fi, sound, brightness, battery,
   power off and restart, displays, and a way back to the normal desktop.
3. **An installable image:** a Debian-based system whose session is HumanityOS, to give an old or
   donated computer a second life as a HumanityOS machine.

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
