#!/usr/bin/env bash
# Set up a Linux Mint (or Ubuntu or Debian) computer as the HumanityOS development box
# (2026-12-09). Why, and what happens after it: docs/ai/linux-dev-box.md.
#
# The operator, 2026-12-09: "while you run my computer comes to a crawl ... what if we move your
# development to the laptop?" So the compiles, tests and game boots move to the laptop, and the
# Windows PC keeps only the Claude app (which drives the laptop over SSH) and the games.
#
# Run it as yourself, NOT with sudo; it asks for your password when a step needs root:
#   bash scripts/linux-dev-box-setup.sh           everything below, in order
#   bash scripts/linux-dev-box-setup.sh --check   only step 1 (what this computer has)
# On a laptop that does not have the repo yet, fetch the script first:
#   curl -fsSLO https://raw.githubusercontent.com/Shaostoul/Humanity/main/scripts/linux-dev-box-setup.sh
#   bash linux-dev-box-setup.sh
# Safe to run again: each step skips what is already done.
#
# What it downloads, and from where (each an official source):
#   Ubuntu/Mint packages   the system's own apt sources
#   Rust                   https://sh.rustup.rs (rustup; the repo's rust-toolchain.toml then picks the version)
#   Node.js 24             https://deb.nodesource.com (NodeSource's apt source for Node 24)
#   GitHub CLI (gh)        https://cli.github.com/packages (GitHub's apt source)
#   just                   crates.io, built with cargo
#   Claude Code            https://claude.ai/install.sh (Anthropic's installer)
#   The repo               https://github.com/Shaostoul/Humanity
#
# It never signs in to anything and never handles a password or a key: signing in to GitHub and to
# Claude are yours, at the end.

set -euo pipefail

REPO_URL="https://github.com/Shaostoul/Humanity.git"
REPO_DIR="${HUMANITY_REPO_DIR:-$HOME/Humanity}"
NODE_MAJOR=24

say()  { printf '\n\033[1m== %s\033[0m\n' "$*"; }
note() { printf '   %s\n' "$*"; }
warn() { printf '   \033[33mNOTE:\033[0m %s\n' "$*"; }
have() { command -v "$1" >/dev/null 2>&1; }

if [ "$(id -u)" -eq 0 ]; then
  echo "Run this as yourself, not with sudo: it installs Rust, Node tools and the repo into YOUR home folder." >&2
  exit 1
fi

# ── 1. What this computer has ──────────────────────────────────────────────────────────────────
check_machine() {
  say "1. What this computer has"
  local cpu threads mem_gb disk_gb
  cpu="$(grep -m1 'model name' /proc/cpuinfo | cut -d: -f2- | sed 's/^ *//')"
  threads="$(nproc)"
  mem_gb="$(awk '/MemTotal/ {printf "%d", $2/1048576 + 0.5}' /proc/meminfo)"
  mkdir -p "$(dirname "$REPO_DIR")"
  disk_gb="$(df -BG --output=avail "$(dirname "$REPO_DIR")" | tail -1 | tr -dc '0-9')"
  note "Processor:  $cpu ($threads threads)"
  note "Memory:     ${mem_gb} GB"
  note "Free disk:  ${disk_gb} GB where the repo goes ($(dirname "$REPO_DIR"))"
  if [ "$mem_gb" -lt 16 ]; then
    warn "Under 16 GB of memory: the build slot will run compiles one at a time and links may wait. It works, slowly."
  fi
  if [ "$disk_gb" -lt 150 ]; then
    warn "Under 150 GB free: one build folder (target/) takes 8 to 10 GB, and each parallel agent's worktree builds its own."
  fi
  if have nvidia-smi && nvidia-smi >/dev/null 2>&1; then
    note "GPU:        $(nvidia-smi --query-gpu=name,driver_version,memory.total --format=csv,noheader)"
    local drv gpu_name
    drv="$(nvidia-smi --query-gpu=driver_version --format=csv,noheader | head -1 | cut -d. -f1)"
    gpu_name="$(nvidia-smi --query-gpu=name --format=csv,noheader | head -1)"
    case "$gpu_name" in
      *"GTX 10"*)
        if [ "${drv:-0}" -ge 590 ] 2>/dev/null; then
          warn "Driver series $drv on a GTX 10 card: NVIDIA dropped these cards from 590 on. Use the 580 series."
        fi ;;
    esac
  else
    warn "No NVIDIA driver is running. Open Driver Manager (Menu > Administration > Driver Manager),"
    warn "choose the nvidia-driver-580 series (NVIDIA's last series for the GTX 10 cards), apply, and restart."
  fi
  if have vulkaninfo; then
    local gpu
    gpu="$(vulkaninfo --summary 2>/dev/null | grep -m1 'deviceName' | cut -d= -f2- | sed 's/^ *//' || true)"
    if [ -n "$gpu" ]; then note "Vulkan:     $gpu"; else warn "vulkaninfo found no Vulkan device: the game cannot draw until the driver above is in."; fi
  fi
  if [ -f /etc/os-release ]; then note "System:     $(. /etc/os-release; echo "$PRETTY_NAME")"; fi
}

check_machine
if [ "${1:-}" = "--check" ]; then exit 0; fi

# ── 2. System packages ─────────────────────────────────────────────────────────────────────────
say "2. System packages (build tools, the libraries the app links, SSH, tmux)"
# build-essential, pkg-config, cmake, clang: compilers and the C parts of some crates.
# libasound2-dev, libudev-dev: the two the desktop build itself needs (as in CI's build-desktop.yml).
# libfontconfig1-dev: the font lookup crate links it. vulkan-tools: vulkaninfo, to see the GPU.
# openssh-server: so the Claude app on the Windows PC can work here. tmux: keeps a session alive.
# cron: runs the build-output guard every hour (step 12); Mint has it already.
PACKAGES=(build-essential pkg-config cmake clang git curl ca-certificates unzip tmux openssh-server
          cron libasound2-dev libudev-dev libfontconfig1-dev vulkan-tools)
MISSING=()
for p in "${PACKAGES[@]}"; do dpkg -s "$p" >/dev/null 2>&1 || MISSING+=("$p"); done
if [ ${#MISSING[@]} -gt 0 ]; then
  note "Installing: ${MISSING[*]}"
  sudo apt-get update
  sudo apt-get install -y "${MISSING[@]}"
else
  note "All there."
fi

# ── 3. SSH, so the Windows PC can reach this computer ─────────────────────────────────────────
say "3. SSH server"
sudo systemctl enable --now ssh >/dev/null 2>&1 || sudo systemctl enable --now sshd
note "Running. This computer is $USER@$(hostname) at: $(hostname -I | awk '{print $1}')"

# ── 4. Staying awake on mains power ────────────────────────────────────────────────────────────
say "4. Keep running with the lid closed while plugged in"
# A sleeping laptop drops every session. On battery it still sleeps as before.
# (grep without -q: with pipefail, -q stopping early would fail the pipe on a match.)
if have gsettings && gsettings list-schemas 2>/dev/null | grep -x org.cinnamon.settings-daemon.plugins.power >/dev/null; then
  gsettings set org.cinnamon.settings-daemon.plugins.power lid-close-ac-action 'nothing'
  gsettings set org.cinnamon.settings-daemon.plugins.power sleep-inactive-ac-timeout 0
  note "Cinnamon: closing the lid on mains power does nothing; no sleep on mains power."
  note "(Change it back any time in System Settings > Power Management.)"
fi
LOGIND_DROPIN=/etc/systemd/logind.conf.d/humanityos-dev-box.conf
if [ ! -f "$LOGIND_DROPIN" ]; then
  sudo mkdir -p /etc/systemd/logind.conf.d
  printf '# Written by scripts/linux-dev-box-setup.sh (HumanityOS): keep running with the lid closed on mains power,\n# also when nobody is signed in on the screen. Delete this file to undo.\n[Login]\nHandleLidSwitchExternalPower=ignore\n' \
    | sudo tee "$LOGIND_DROPIN" >/dev/null
  note "Also when nobody is signed in: $LOGIND_DROPIN (takes effect after the next restart)."
fi

# ── 5. The repo ────────────────────────────────────────────────────────────────────────────────
say "5. The HumanityOS repo"
if [ -d "$REPO_DIR/.git" ]; then
  note "Already at $REPO_DIR"
else
  git clone "$REPO_URL" "$REPO_DIR"
fi
if [ -z "$(git config --global user.name || true)" ] || [ -z "$(git config --global user.email || true)" ]; then
  warn "git does not know who you are yet. Run these with your own name and email:"
  warn "  git config --global user.name \"Your Name\""
  warn "  git config --global user.email \"you@example.com\""
fi

# ── 6. Rust, at the version the repo pins ──────────────────────────────────────────────────────
say "6. Rust"
if ! have rustup && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile default
fi
# shellcheck disable=SC1091
. "$HOME/.cargo/env"
PINNED="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$REPO_DIR/rust-toolchain.toml")"
( cd "$REPO_DIR" && rustup toolchain install )
rustup default "$PINNED" >/dev/null
note "rustc: $(rustc -V)  (rust-toolchain.toml pins $PINNED)"

# ── 7. Node.js 24 ──────────────────────────────────────────────────────────────────────────────
say "7. Node.js $NODE_MAJOR (the dev tools and rigs are Node scripts)"
node_major="$( (have node && node -p 'process.versions.node.split(".")[0]') || echo 0)"
if [ "$node_major" -lt "$NODE_MAJOR" ]; then
  curl -fsSL "https://deb.nodesource.com/setup_${NODE_MAJOR}.x" | sudo -E bash -
  sudo apt-get install -y nodejs
fi
note "node: $(node -v)"

# ── 8. GitHub CLI ──────────────────────────────────────────────────────────────────────────────
say "8. GitHub CLI (gh)"
if ! have gh; then
  sudo mkdir -p -m 755 /etc/apt/keyrings
  curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg | sudo tee /etc/apt/keyrings/githubcli-archive-keyring.gpg >/dev/null
  sudo chmod go+r /etc/apt/keyrings/githubcli-archive-keyring.gpg
  echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" \
    | sudo tee /etc/apt/sources.list.d/github-cli.list >/dev/null
  sudo apt-get update
  sudo apt-get install -y gh
fi
note "$(gh --version | head -1)"

# ── 9. just (every dev recipe is in the Justfile) ──────────────────────────────────────────────
say "9. just"
if ! have just; then
  cargo install just --locked
fi
note "$(just --version)"

# ── 10. The build slot and the git hooks ───────────────────────────────────────────────────────
say "10. The build slot (compiles take turns for memory) and the pre-commit hooks"
( cd "$REPO_DIR" && just build-slot && just install-hooks )

# ── 11. Claude Code ────────────────────────────────────────────────────────────────────────────
say "11. Claude Code"
# The Claude app on Windows installs its own copy here the first time it connects over SSH; this
# one is for a session you start on this computer (in tmux) and follow from your phone.
if ! have claude && [ ! -x "$HOME/.local/bin/claude" ]; then
  curl -fsSL https://claude.ai/install.sh | bash
fi
note "$("$HOME/.local/bin/claude" --version 2>/dev/null || claude --version 2>/dev/null || echo 'installed; open a new terminal to use it')"

# ── 12. The build-output guard, every hour ─────────────────────────────────────────────────────
say "12. The build-output guard (every hour: cargo never deletes its old build folders)"
# The Windows PC runs scripts/pc-disk-guard.js every hour from Task Scheduler; this is the laptop's
# twin, one line in your own crontab (2026-12-15). Each worktree's target/ folder is 8 to 10 GB and
# nothing else ever deletes one. The guard deletes build output only (old builds, the target/ of a
# worktree nobody built in for 48 hours, more once the disk passes 75% and 85%), never source, saves
# or git data, and past its first step it waits while cargo, rustc or HumanityOS runs. --drive makes
# it measure the disk the repo is on. Undo: crontab -e, delete the line.
GUARD_LINE="17 * * * * cd \"$REPO_DIR\" && node scripts/pc-disk-guard.js --drive \"$REPO_DIR\" >/dev/null 2>&1"
# (grep without -q, as in step 4; no crontab yet makes crontab -l fail, which lands in the else.)
if crontab -l 2>/dev/null | grep -F 'scripts/pc-disk-guard.js' >/dev/null; then
  note "Already in your crontab."
else
  { crontab -l 2>/dev/null || true; printf '%s\n' "$GUARD_LINE"; } | crontab -
  note "Added to your crontab: 17 minutes past every hour. Its log: ~/AppData/Local/HumanityOS/disk-guard.log"
fi

# ── What is left, and only you can do it ───────────────────────────────────────────────────────
say "Done. What is left is yours (signing in is never done for you):"
note "1. GitHub:  gh auth login   then   gh auth setup-git"
note "2. Claude:  claude   then type /login"
note "3. On the Windows PC, in the Claude app: a new SSH environment for $USER@$(hostname -I | awk '{print $1}'),"
note "   folder $REPO_DIR (docs/ai/linux-dev-box.md, 'Talking to Claude')."
note "4. Claude's memory from the Windows PC belongs in:"
note "   $HOME/.claude/projects/$(printf '%s' "$REPO_DIR" | tr '/' '-')/memory/"
note "5. To open HumanityOS when you sign in: start it, then Settings > Account > 'Open HumanityOS when I sign in'."
note "6. Then check everything development needs, with the fix for anything missing:  cd $REPO_DIR && just doctor"
