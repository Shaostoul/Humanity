#!/usr/bin/env bash
# HumanityOS on Linux in one run: play it, and if you like, develop it (2026-12-16).
#
# The operator, 2026-12-16: "Let's do a fresh linux install to full HOS gameplay and dev
# environment? Maybe a script that someone can download and does everything. Let's also assume the
# person has zero Linux experience prior to setup, just to ensure we help everyone with the same
# guide."
#
# The guide that goes with it, from a Windows PC to playing: docs/user/install-linux.md (the
# Library's "Install on Linux"). The website serves this very file at
# https://united-humanity.us/install-linux.sh (scripts/sync-web-root.sh copies it there on every
# deploy), so the guide's one line always runs the newest copy. It replaced
# scripts/linux-dev-box-setup.sh, the operator's laptop setup, which is now --dev-box below: one
# script and one guide for everyone (KISS, CLAUDE.md).
#
# Run it as yourself, never with sudo; it asks for your password once, when a step needs it:
#   wget -qO install-linux.sh https://united-humanity.us/install-linux.sh && bash install-linux.sh
#
#   bash install-linux.sh              asks what to set up
#   bash install-linux.sh --play       the game, in your menu
#   bash install-linux.sh --develop    the game, the development tools and the code (~/Humanity)
#   bash install-linux.sh --dev-box    --develop, plus the project's own development laptop: an SSH
#                                      server, awake with the lid closed on mains power, tmux and
#                                      Claude Code (docs/ai/linux-dev-box.md)
#   bash install-linux.sh --check      only says what this computer has; changes nothing
#   bash install-linux.sh --uninstall  removes the game and its menu entry; keeps your own data
#   --yes                              takes every question's default (for tests and scripts)
# Safe to run again: each step skips what is done, and the game is replaced only by a newer release,
# with the one before it kept beside it (~/Games/HumanityOS.previous).
#
# What it downloads, and from where (each the official source):
#   The game               https://united-humanity.us/releases/ (this project's own copy of each release)
#   Its menu icon          https://united-humanity.us/shared/icons/icon-512.png
#   Linux packages         the system's own apt sources (Linux Mint, Ubuntu, Debian)
#   Rust                   https://sh.rustup.rs (rustup; the code's rust-toolchain.toml picks the version)
#   Node.js 26             https://deb.nodesource.com (NodeSource's apt source)
#   GitHub CLI (gh)        https://cli.github.com/packages (GitHub's apt source)
#   just                   crates.io, built with cargo
#   The code               https://github.com/Shaostoul/Humanity
#   Claude Code            https://claude.ai/install.sh, only with --dev-box or if you say yes: AI is
#                          optional, never required (CLAUDE.md)
#
# It never signs in to anything and never sees a password: your password goes only to sudo, the
# system's own prompt. Signing in to GitHub (and to Claude) is yours, at the end. Everything it
# prints is also kept in ~/humanityos-install.log, to share when asking for help.
#
# Tested from scratch in a fresh Ubuntu 24.04 (the base of Linux Mint 22) on every change to this
# file: .github/workflows/install-linux.yml. Its functions: scripts/tests/install-linux.test.js.

set -euo pipefail

SITE="https://united-humanity.us"
MANIFEST_URL="${HUMANITY_RELEASES_MANIFEST:-$SITE/releases/manifest.json}"
ICON_URL="$SITE/shared/icons/icon-512.png"
REPO_URL="https://github.com/Shaostoul/Humanity.git"
REPO_DIR="${HUMANITY_REPO_DIR:-$HOME/Humanity}"
GAME_DIR="${HUMANITY_GAME_DIR:-$HOME/Games/HumanityOS}"
SHARE_DIR="${XDG_DATA_HOME:-$HOME/.local/share}"
APPS_DIR="$SHARE_DIR/applications"
ICON_FILE="$SHARE_DIR/icons/hicolor/512x512/apps/humanityos.png"
MENU_FILE="$APPS_DIR/humanityos.desktop"
LOG="$HOME/humanityos-install.log"
# The major of the Node the project pins (.node-version, 26.15.1: the first with Node's fix for a
# process.exit deadlock, BUG-574); scripts/tests/node-version.test.js holds the two equal.
NODE_MAJOR=26
# The Linux build is made on Ubuntu 22.04 (.github/workflows/build-desktop.yml), so it needs the C
# library of 22.04 or newer; the download page says the same.
GLIBC_MIN="2.35"
# Free space each choice needs, in GB. The game: its download, then its world,
# which the app brings by itself (about 1 GB in place). Developing: the code with its history (about 2.5 GB), one build
# folder (8 to 10 GB, docs/contributor/setup-linux.md) and the toolchains.
PLAY_GB=3
DEVELOP_GB=25

# ── Small helpers ──────────────────────────────────────────────────────────────────────────────
BOLD="" YELLOW="" RED="" PLAIN=""
say()  { printf '\n%s== %s%s\n' "$BOLD" "$*" "$PLAIN"; }
note() { printf '   %s\n' "$*"; }

# The app's own words for a key of data/i18n/en.json (dotted: settings.start_at_sign_in), read from
# the code in $REPO_DIR, so what this script tells a person to click is what the app shows: the
# dev-box ending named a switch that had been renamed (GitHub issue 11, 2026-12-16). Glossary marks
# ([[term]], [[words|term]]) become plain words. The key itself if the words cannot be read.
app_words() {
  ( cd "$REPO_DIR" 2>/dev/null && node -e '
    let v = require("./data/i18n/en.json");
    for (const k of process.argv[1].split(".")) v = v && v[k];
    if (typeof v !== "string") process.exit(1);
    process.stdout.write(v.replace(/\[\[(?:([^\]|]*)\|)?([^\]]*)\]\]/g, (m, words, term) => words || term));
  ' "$1" ) 2>/dev/null || printf '%s' "$1"
}
warn() { printf '   %sNOTE:%s %s\n' "$YELLOW" "$PLAIN" "$*"; }
fail() { printf '\n   %sSTOPPED:%s %s\n' "$RED" "$PLAIN" "$*" >&2; exit 1; }
have() { command -v "$1" >/dev/null 2>&1; }

ASSUME_YES=0
HAS_TTY=0
# A question waits for an answer only when someone can type one: never under --yes, and never
# without a terminal (a test, or a pipe with no keyboard behind it); then the default is taken.
ask() {
  local question="$1" default="$2" answer=""
  if [ "$ASSUME_YES" = 1 ] || [ "$HAS_TTY" = 0 ]; then printf '%s\n' "$default"; return; fi
  printf '%s ' "$question" > /dev/tty
  IFS= read -r answer < /dev/tty || answer=""
  printf '%s\n' "${answer:-$default}"
}
# yes_no "question" y|n: true when the answer is yes. The default is the capital letter shown.
yes_no() {
  local hint="[y/N]" a
  [ "$2" = y ] && hint="[Y/n]"
  a="$(ask "   $1 $hint" "$2")"
  case "${a,,}" in y|yes) return 0 ;; *) return 1 ;; esac
}

# version_ge A B: true when version A is B or newer (2.39 >= 2.35; 2.4 < 2.35 is false: 4 > 35 is not).
version_ge() {
  local a b i
  IFS=. read -r -a a <<< "$1"
  IFS=. read -r -a b <<< "$2"
  for ((i = 0; i < ${#b[@]}; i++)); do
    local x="${a[i]:-0}" y="${b[i]:-0}"
    if ((10#$x > 10#$y)); then return 0; fi
    if ((10#$x < 10#$y)); then return 1; fi
  done
  return 0
}

# The newest release's Linux download, from the release list on standard input
# (scripts/vps/regen-releases-manifest writes it, newest tag first, one "url" per file).
latest_linux_url() {
  grep -o '"url": *"[^"]*/HumanityOS-linux-x64\.tar\.gz"' | head -n 1 | sed 's/.*"\(https[^"]*\)"$/\1/' || true
}
# What to say of a download before it starts: its size as the list on stdin gives it and, when that release
# also has everything in one file (since 2027-01-01 the game's world is no longer in this one), what comes later.
download_words() {
  local url="$1" list mb whole
  list="$(tr -d '\n\r' | grep -o '{[^{}]*}' || true)"
  mb="$(grep -F "\"$url\"" <<< "$list" | grep -o '"size": *[0-9]*' | awk 'NR == 1 {printf "%.0f", $2 / 1000000}' || true)"
  whole="$(grep -F "\"${url%.tar.gz}-whole.zip\"" <<< "$list" || true)"
  [ -n "$mb" ] && printf '%s MB' "$mb" || printf 'a large file'
  [ -n "$whole" ] && printf "; the game's world comes by itself once it runs"
  return 0
}
# The release a download belongs to: .../releases/v0.1589.10/HumanityOS-linux-x64.tar.gz -> v0.1589.10
release_tag_of() {
  local u="${1%/*}"
  printf '%s\n' "${u##*/}"
}

# The menu entry (the freedesktop.org Desktop Entry format every Linux desktop reads). Exec is quoted
# whole, as the specification allows, so a home folder with a space still starts it.
desktop_entry() {
  local program="$1" folder="$2" icon="$3"
  printf '[Desktop Entry]\nType=Application\nName=HumanityOS\nGenericName=Cooperative platform and game\n'
  printf 'Comment=Your tools for real life, and a game world to walk into\n'
  printf 'Exec="%s"\nPath=%s\n' "$program" "$folder"
  [ -n "$icon" ] && printf 'Icon=%s\n' "$icon"
  printf 'Terminal=false\nCategories=Game;\n'
}

# The program inside the release's folder. The release names it after its platform
# (HumanityOS-linux-x64, build-desktop.yml's asset_name); the bare name is accepted too.
game_program() {
  local d="$1"
  if [ -f "$d/HumanityOS-linux-x64" ]; then printf '%s\n' "$d/HumanityOS-linux-x64"
  elif [ -f "$d/HumanityOS" ]; then printf '%s\n' "$d/HumanityOS"
  fi
}

free_gb() {  # free space, in whole GB, on the disk that holds the folder $1 (or its nearest parent)
  local d="$1"
  while [ ! -d "$d" ]; do d="$(dirname "$d")"; done
  df -Pk "$d" | awk 'NR==2 {print int($4 / 1048576)}'
}

download() {  # download URL FILE, with a progress bar
  if have curl; then curl -fL --retry 3 --retry-delay 5 --progress-bar -o "$2" "$1"
  else wget -q --show-progress -O "$2" "$1"; fi
}
download_text() {  # print what is at URL
  if have curl; then curl -fsSL --retry 3 "$1"; else wget -qO- "$1"; fi
}

installed() {  # true when the Debian package $1 is installed
  [ "$(dpkg-query -W -f='${Status}' "$1" 2>/dev/null)" = "install ok installed" ]
}
apt_install() {  # install whichever of the packages named are missing
  local missing=() p
  for p in "$@"; do installed "$p" || missing+=("$p"); done
  if [ ${#missing[@]} -eq 0 ]; then note "All there."; return; fi
  note "Installing: ${missing[*]}"
  sudo DEBIAN_FRONTEND=noninteractive apt-get -o DPkg::Lock::Timeout=600 install -y "${missing[@]}"
}
alsa_runtime() {  # the sound library's package: renamed libasound2t64 in Ubuntu 24.04 and Mint 22
  if apt-cache show libasound2t64 >/dev/null 2>&1; then echo libasound2t64; else echo libasound2; fi
}

# ── 1. What this computer has ──────────────────────────────────────────────────────────────────
NEEDS_DRIVER=0
check_machine() {
  say "1. What this computer has"
  if [ -f /etc/os-release ]; then note "System:     $(. /etc/os-release; echo "${PRETTY_NAME:-$NAME}")"; fi
  note "Processor:  $(uname -m), $(nproc) threads"
  local mem_gb glibc
  mem_gb="$(awk '/^MemTotal/ {printf "%d", $2 / 1048576 + 0.5}' /proc/meminfo)"
  note "Memory:     ${mem_gb} GB"
  note "Free disk:  $(free_gb "$HOME") GB in your home folder"
  glibc="$(ldd --version 2>/dev/null | head -n 1 | grep -o '[0-9][0-9.]*$' || true)"
  [ -n "$glibc" ] && note "C library:  glibc $glibc"
  if [ "$(uname -m)" != "x86_64" ]; then
    warn "This processor is $(uname -m). The HumanityOS app is built for 64-bit Intel and AMD processors"
    warn "(x86_64) only so far, so it cannot run here. The website works in this computer's browser: $SITE"
  fi
  if [ -n "$glibc" ] && ! version_ge "$glibc" "$GLIBC_MIN"; then
    warn "glibc $glibc is older than $GLIBC_MIN: the game needs Linux Mint 21, Ubuntu 22.04, Debian 12 or newer."
  fi
  check_graphics
}

check_graphics() {
  local cards=""
  if have lspci; then cards="$(lspci 2>/dev/null | grep -Ei 'vga|3d controller|display controller' || true)"; fi
  if [ -n "$cards" ]; then
    while IFS= read -r line; do note "Graphics:   ${line#*: }"; done <<< "$cards"
  fi
  case "${cards,,}" in
    *nvidia*)
      if have nvidia-smi && nvidia-smi >/dev/null 2>&1; then
        local name drv
        name="$(nvidia-smi --query-gpu=name --format=csv,noheader | head -n 1 || true)"
        drv="$(nvidia-smi --query-gpu=driver_version --format=csv,noheader | head -n 1 || true)"
        note "NVIDIA driver $drv is running."
        # NVIDIA's 580 series is the last for the GTX 10 cards (Pascal): docs/ai/linux-dev-box.md.
        case "$name" in
          *"GTX 10"*)
            if [ "${drv%%.*}" -ge 590 ] 2>/dev/null; then
              warn "Driver series ${drv%%.*} on a GTX 10 card: NVIDIA dropped these cards from 590 on. Choose the 580 series in Driver Manager."
            fi ;;
        esac
      else
        NEEDS_DRIVER=1
        warn "This computer has an NVIDIA graphics card, but its driver is not running yet."
        warn "The 3D world needs it (the app's pages work without it). Linux Mint: Menu > Administration >"
        warn "Driver Manager, choose the recommended NVIDIA driver, Apply Changes, then restart."
        warn "Ubuntu: Software & Updates, the Additional Drivers tab. (GTX 10 cards: the 580 series.)"
      fi ;;
  esac
  if have vulkaninfo; then
    local devices
    devices="$(vulkaninfo --summary 2>/dev/null | grep 'deviceName' | sed 's/.*= *//' || true)"
    if [ -z "$devices" ]; then
      warn "No Vulkan graphics device answered: the 3D world cannot draw until a graphics driver is in."
    else
      while IFS= read -r d; do note "Vulkan:     $d"; done <<< "$devices"
      case "${devices,,}" in
        *llvmpipe*)
          if [ "$(grep -vic llvmpipe <<< "$devices")" = 0 ]; then
            warn "Only a software renderer (llvmpipe) answered: the app's pages work, the 3D world needs a real graphics driver."
          fi ;;
      esac
    fi
  fi
}

# ── 2. What to set up ──────────────────────────────────────────────────────────────────────────
MODE=""
choose_mode() {
  [ -n "$MODE" ] && return
  if [ "$ASSUME_YES" = 1 ] || [ "$HAS_TTY" = 0 ]; then MODE=play; return; fi
  say "2. What would you like to set up?"
  note "1) Play HumanityOS                (about $PLAY_GB GB of free disk while it installs)"
  note "2) Play and develop HumanityOS    (about $DEVELOP_GB GB: the tools, the code and its build folder)"
  case "$(ask "   Type 1 or 2, then press Enter [1]:" 1)" in
    2) MODE=develop ;;
    *) MODE=play ;;
  esac
}

# The questions come first, together, so the rest can run while you are away from the keyboard.
GIT_NAME="" GIT_EMAIL="" WANT_CLAUDE=0
ask_questions() {
  [ "$MODE" = play ] && return
  if [ -z "$(git config --global user.name 2>/dev/null || true)" ] && [ "$ASSUME_YES" = 0 ] && [ "$HAS_TTY" = 1 ]; then
    note ""
    note "Git, the tool that keeps the code's history, writes a name and an email on every change you"
    note "make. Both become public when a change goes to GitHub, so use what you are happy to show."
    GIT_NAME="$(ask "   Your name (or press Enter to skip):" "")"
    if [ -n "$GIT_NAME" ]; then GIT_EMAIL="$(ask "   Your email (or press Enter to skip):" "")"; fi
  fi
  if [ "$MODE" = dev-box ]; then WANT_CLAUDE=1; return; fi
  if ! have claude && [ ! -x "$HOME/.local/bin/claude" ]; then
    note ""
    note "Claude Code is the AI helper the project's own development uses. It is optional: every tool"
    note "here works without it, and it needs a Claude account of your own."
    if yes_no "Install Claude Code?" n; then WANT_CLAUDE=1; fi
  fi
}

# ── 3. System packages (the only steps that need your password) ────────────────────────────────
system_packages() {
  if ! have apt-get; then
    if [ "$MODE" = play ]; then
      say "3. System packages"
      note "This system has no apt (it is not Linux Mint, Ubuntu or Debian), so this step is skipped:"
      note "the game itself needs only what is here. Its graphics driver is the system's own."
      have curl || have wget || fail "Neither curl nor wget is installed, so nothing can be downloaded. Install one with this system's package manager, then run this again."
      return
    fi
    fail "Developing needs the packages docs/contributor/setup-linux.md lists, installed with this system's own package manager: this script knows apt only (Linux Mint, Ubuntu, Debian). The game alone works anywhere: bash install-linux.sh --play"
  fi
  say "3. System packages"
  if ! sudo -n true 2>/dev/null; then
    note "Linux asks for the password you sign in with, to install system packages."
    note "Nothing appears while you type it, not even dots: that is normal. Type it and press Enter."
    sudo -v || fail "sudo refused. The first account made when Linux was installed can use sudo; on another account, ask whoever set the computer up."
  fi
  # Lock::Timeout: a fresh Linux Mint or Ubuntu often runs its own update check in the first minutes,
  # which holds the package lock; this waits for it instead of failing with "Could not get lock". The
  # lists are refreshed first because alsa_runtime asks them for a name, and a system whose lists
  # were never fetched (a fresh container) knows no package at all.
  sudo apt-get -o DPkg::Lock::Timeout=600 update
  # The game: a downloader, Vulkan's loader and the Mesa drivers (AMD and Intel graphics draw through
  # them; vulkan-tools gives vulkaninfo), and the two libraries the program links (sound, devices).
  local pkgs=(curl ca-certificates libvulkan1 mesa-vulkan-drivers vulkan-tools pciutils libudev1 "$(alsa_runtime)")
  if [ "$MODE" != play ]; then
    # Developing: the compilers and the C parts of some crates (SQLite is compiled in), the two
    # development libraries the desktop build links (as CI's build-desktop.yml installs), the font
    # lookup crate's library, git, and cron for the hourly build-folder guard (step 7).
    pkgs+=(build-essential pkg-config cmake clang git unzip cron libasound2-dev libudev-dev libfontconfig1-dev)
  fi
  if [ "$MODE" = dev-box ]; then
    # openssh-server: so the Claude app on the Windows PC can work here. tmux: keeps a session alive.
    pkgs+=(openssh-server tmux)
  fi
  apt_install "${pkgs[@]}"
  [ "$MODE" = play ] && return

  local node_major
  node_major="$( (have node && node -p 'process.versions.node.split(".")[0]') || echo 0)"
  if [ "$node_major" -lt "$NODE_MAJOR" ]; then
    note "Node.js $NODE_MAJOR (the project's tools and checks are Node scripts), from NodeSource:"
    curl -fsSL "https://deb.nodesource.com/setup_${NODE_MAJOR}.x" | sudo -E DEBIAN_FRONTEND=noninteractive bash -
    sudo DEBIAN_FRONTEND=noninteractive apt-get -o DPkg::Lock::Timeout=600 install -y nodejs
  fi
  note "node $(node -v)"

  if ! have gh; then
    note "The GitHub CLI (gh), to sign in to GitHub and send your changes, from GitHub's own source:"
    sudo mkdir -p -m 755 /etc/apt/keyrings
    curl -fsSL https://cli.github.com/packages/githubcli-archive-keyring.gpg | sudo tee /etc/apt/keyrings/githubcli-archive-keyring.gpg >/dev/null
    sudo chmod go+r /etc/apt/keyrings/githubcli-archive-keyring.gpg
    echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/githubcli-archive-keyring.gpg] https://cli.github.com/packages stable main" \
      | sudo tee /etc/apt/sources.list.d/github-cli.list >/dev/null
    sudo apt-get -o DPkg::Lock::Timeout=600 update
    sudo DEBIAN_FRONTEND=noninteractive apt-get -o DPkg::Lock::Timeout=600 install -y gh
  fi
  note "$(gh --version | head -n 1)"

  if [ "$MODE" = dev-box ]; then dev_box_system; fi
}

# The project's development laptop (docs/ai/linux-dev-box.md): reachable over SSH from the Windows
# PC, and awake with the lid closed while it is plugged in. On battery it still sleeps as before.
dev_box_system() {
  note "SSH server:"
  sudo systemctl enable --now ssh >/dev/null 2>&1 || sudo systemctl enable --now sshd
  note "running. This computer is $USER@$(hostname) at: $(hostname -I | awk '{print $1}')"
  # (grep without -q: with pipefail, -q stopping early would fail the pipe on a match.)
  if have gsettings && gsettings list-schemas 2>/dev/null | grep -x org.cinnamon.settings-daemon.plugins.power >/dev/null; then
    gsettings set org.cinnamon.settings-daemon.plugins.power lid-close-ac-action 'nothing'
    gsettings set org.cinnamon.settings-daemon.plugins.power sleep-inactive-ac-timeout 0
    note "Cinnamon: closing the lid on mains power does nothing; no sleep on mains power."
    note "(Change it back any time in System Settings > Power Management.)"
  fi
  local dropin=/etc/systemd/logind.conf.d/humanityos-dev-box.conf
  if [ ! -f "$dropin" ]; then
    sudo mkdir -p /etc/systemd/logind.conf.d
    printf '# Written by scripts/install-linux.sh --dev-box (HumanityOS): keep running with the lid closed on mains power,\n# also when nobody is signed in on the screen. Delete this file to undo.\n[Login]\nHandleLidSwitchExternalPower=ignore\n' \
      | sudo tee "$dropin" >/dev/null
    note "Also when nobody is signed in: $dropin (takes effect after the next restart)."
  fi
}

# ── 4. The game ────────────────────────────────────────────────────────────────────────────────
install_game() {
  say "4. The game"
  local list url tag have_tag="" program
  list="$(download_text "$MANIFEST_URL")" || fail "Could not reach $SITE to find the newest release. Check the internet connection, then run this again."
  url="$(latest_linux_url <<< "$list")"
  [ -n "$url" ] || fail "The release list at $MANIFEST_URL names no Linux download. Please report this (the Bugs page on $SITE)."
  tag="$(release_tag_of "$url")"
  [ -f "$GAME_DIR/.installed-release" ] && have_tag="$(cat "$GAME_DIR/.installed-release")"
  program="$(game_program "$GAME_DIR")"
  if [ -n "$program" ] && [ "$have_tag" = "$tag" ]; then
    note "Already installed: $tag, the newest release."
  else
    local parent free
    parent="$(dirname "$GAME_DIR")"
    free="$(free_gb "$parent")"
    if [ "$free" -lt "$PLAY_GB" ]; then
      fail "Only $free GB free in $parent; installing the game needs about $PLAY_GB GB. Free some space, then run this again."
    fi
    if pgrep -x "HumanityOS-linux-x64" >/dev/null 2>&1 || pgrep -x HumanityOS >/dev/null 2>&1; then
      warn "HumanityOS is open. It keeps running; the new release starts the next time you open it."
    fi
    mkdir -p "$parent"
    # What an interrupted run left behind.
    rm -rf "$parent"/.HumanityOS-*.tar.gz.part "$parent"/.HumanityOS-new.*
    local archive="$parent/.HumanityOS-$tag.tar.gz.part" tmp
    note "Downloading HumanityOS $tag ($(download_words "$url" <<< "$list")) from $SITE:"
    download "$url" "$archive" || { rm -f "$archive"; fail "The download stopped. Check the internet connection, then run this again."; }
    note "Checking the download, then unpacking it..."
    gzip -t "$archive" 2>/dev/null || { rm -f "$archive"; fail "The download arrived damaged. Run this again to download it once more."; }
    tmp="$(mktemp -d "$parent/.HumanityOS-new.XXXXXX")"
    tar xzf "$archive" -C "$tmp"
    rm -f "$archive"
    [ -n "$(game_program "$tmp/HumanityOS")" ] || { rm -rf "$tmp"; fail "The download has no program inside. Please report this (the Bugs page on $SITE)."; }
    if [ -d "$GAME_DIR" ]; then
      # Anything you changed in the game's own files (a mod is an edit to its data folder) stays in
      # the previous folder, until the next update replaces it.
      rm -rf "$GAME_DIR.previous"
      mv "$GAME_DIR" "$GAME_DIR.previous"
      note "The release you had is kept in $GAME_DIR.previous"
    fi
    mv "$tmp/HumanityOS" "$GAME_DIR"
    rmdir "$tmp"
    printf '%s\n' "$tag" > "$GAME_DIR/.installed-release"
    program="$(game_program "$GAME_DIR")"
    chmod +x "$program"
    note "Installed HumanityOS $tag in $GAME_DIR"
  fi
  local missing
  missing="$(ldd "$program" 2>/dev/null | awk '/not found/ {print $1}' | tr '\n' ' ' || true)"
  if [ -n "$missing" ]; then warn "Libraries the program needs and this system lacks: $missing"; fi

  # The menu entry, with the project's icon (from the website; the release itself carries none).
  mkdir -p "$APPS_DIR" "$(dirname "$ICON_FILE")"
  local icon=""
  if [ -s "$ICON_FILE" ] || download_text "$ICON_URL" > "$ICON_FILE.part" 2>/dev/null; then
    [ -s "$ICON_FILE.part" ] && mv "$ICON_FILE.part" "$ICON_FILE"
    icon="humanityos"
  fi
  rm -f "$ICON_FILE.part"
  desktop_entry "$program" "$GAME_DIR" "$icon" > "$MENU_FILE"
  have update-desktop-database && update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
  note "In your menu: HumanityOS (under Games)."
}

# ── 5. The code, and the Rust the code pins ────────────────────────────────────────────────────
install_code() {
  say "5. The code"
  if [ -d "$REPO_DIR/.git" ]; then
    note "Already at $REPO_DIR"
  else
    note "Downloading the code and its history (about 1.1 GB) to $REPO_DIR:"
    git clone "$REPO_URL" "$REPO_DIR"
  fi
  if [ -n "$GIT_NAME" ]; then git config --global user.name "$GIT_NAME"; note "git name: $GIT_NAME"; fi
  if [ -n "$GIT_EMAIL" ]; then git config --global user.email "$GIT_EMAIL"; note "git email set"; fi

  say "6. Rust, at the version the code pins"
  if ! have rustup && [ ! -x "$HOME/.cargo/bin/rustup" ]; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain none --profile default
  fi
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
  local pinned
  pinned="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$REPO_DIR/rust-toolchain.toml")"
  ( cd "$REPO_DIR" && rustup toolchain install )
  rustup default "$pinned" >/dev/null
  note "$(rustc -V)  (rust-toolchain.toml pins $pinned)"
  if ! have just; then
    note "just, the project's command runner (every development command is a recipe in the Justfile):"
    cargo install just --locked
  fi
  note "$(just --version)"
}

# ── 7. The project's own tools ─────────────────────────────────────────────────────────────────
project_tools() {
  say "7. The project's own tools"
  ( cd "$REPO_DIR" && npm ci --no-audit --no-fund )
  # The build slot makes compiles take turns for memory; the hooks run CI's checks before a commit.
  ( cd "$REPO_DIR" && just build-slot && just install-hooks )
  # The build-folder guard, every hour: cargo never deletes old build output, and each build folder
  # is 8 to 10 GB. It deletes build output only (old builds, a worktree's target/ nobody built in for
  # 48 hours, more past 75% and 85% full), never source, saves or git data, and waits while cargo,
  # rustc or HumanityOS runs. The Windows PC runs the same script from Task Scheduler. Undo:
  # crontab -e, delete the line.
  local line="17 * * * * cd \"$REPO_DIR\" && node scripts/pc-disk-guard.js --drive \"$REPO_DIR\" >/dev/null 2>&1"
  # (grep without -q, as above; no crontab yet makes crontab -l fail, which lands in the else.)
  if crontab -l 2>/dev/null | grep -F 'scripts/pc-disk-guard.js' >/dev/null; then
    note "The build-folder guard is already in your crontab."
  else
    { crontab -l 2>/dev/null || true; printf '%s\n' "$line"; } | crontab -
    note "The build-folder guard runs at 17 minutes past every hour (your crontab)."
  fi
  if [ "$WANT_CLAUDE" = 1 ]; then
    if ! have claude && [ ! -x "$HOME/.local/bin/claude" ]; then
      note "Claude Code, from Anthropic's installer:"
      curl -fsSL https://claude.ai/install.sh | bash
    fi
    note "$("$HOME/.local/bin/claude" --version 2>/dev/null || claude --version 2>/dev/null || echo 'Claude Code is installed; open a new terminal to use it')"
  fi
}

# ── Remove the game ────────────────────────────────────────────────────────────────────────────
uninstall_game() {
  say "Removing the game"
  rm -rf "$GAME_DIR" "$GAME_DIR.previous"
  rm -f "$MENU_FILE" "$ICON_FILE"
  note "Removed $GAME_DIR and its menu entry."
  note "Kept: your own data in $SHARE_DIR/HumanityOS (your identity, saves and settings; delete that"
  note "folder only if you mean to lose them, and only with your recovery phrase written down)."
  [ -d "$REPO_DIR/.git" ] && note "Kept: the code in $REPO_DIR"
  true
}

# ── The end ────────────────────────────────────────────────────────────────────────────────────
finish() {
  say "Done"
  if [ "$NEEDS_DRIVER" = 1 ]; then
    note "First: install the NVIDIA driver (Driver Manager), then restart the computer."
  fi
  note "Play: open the menu and choose HumanityOS (under Games)."
  note "Update later: run the same line again; it installs a newer release when there is one."
  [ "$MODE" = play ] && return
  note ""
  note "What is left is yours (nothing here signs in for you):"
  note "1. Open a NEW terminal window, so it finds the tools just installed."
  note "2. Sign in to GitHub:  gh auth login   then   gh auth setup-git"
  if [ "$WANT_CLAUDE" = 1 ]; then note "3. Sign in to Claude:  claude   then type /login"; fi
  note "Then the first build: docs/contributor/first-build-and-run.md (cd ~/Humanity, then just --list)."
  if [ "$MODE" = dev-box ]; then
    note ""
    note "The development laptop (docs/ai/linux-dev-box.md):"
    note "- On the Windows PC, in the Claude app: a new SSH environment for $USER@$(hostname -I | awk '{print $1}'), folder $REPO_DIR."
    note "- Claude's memory from the Windows PC belongs in:"
    note "  $HOME/.claude/projects/$(printf '%s' "$REPO_DIR" | tr '/' '-')/memory/"
    note "- To open HumanityOS when you sign in: start it, then in Settings > Account, under '$(app_words settings.start_at_sign_in)', choose '$(app_words settings.start_at_sign_in_open)'."
  fi
  say "Everything development needs, checked (just doctor)"
  ( cd "$REPO_DIR" && just doctor ) || note "(The lines marked MISSING above say how to fix each one; the sign-ins are expected until you do them.)"
}

usage() {  # the "Run it as yourself" lines at the top of this file
  sed -n '/^#   wget -qO/,/^#   --yes/p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'
}

main() {
  local check_only=0 uninstall=0 arg
  for arg in "$@"; do
    case "$arg" in
      --play) MODE=play ;;
      --develop) MODE=develop ;;
      --dev-box) MODE=dev-box ;;
      --check) check_only=1 ;;
      --uninstall) uninstall=1 ;;
      --yes|-y) ASSUME_YES=1 ;;
      -h|--help) usage; exit 0 ;;
      *) echo "Unknown option: $arg (bash install-linux.sh --help lists them)" >&2; exit 2 ;;
    esac
  done
  if [ "$(id -u)" -eq 0 ]; then
    fail "Run this as yourself, without sudo: it installs into YOUR home folder, and asks for your password itself when a step needs it."
  fi
  [ "$(uname -s)" = Linux ] || fail "This script is for Linux. Other systems: the download page, $SITE/download"
  if (exec < /dev/tty) 2>/dev/null; then HAS_TTY=1; fi
  if [ -t 1 ]; then BOLD=$'\033[1m' YELLOW=$'\033[33m' RED=$'\033[31m' PLAIN=$'\033[0m'; fi
  # Everything printed from here on also goes to the log, colours and all.
  exec > >(tee -a "$LOG") 2>&1
  printf '\n----- %s: bash install-linux.sh %s\n' "$(date '+%Y-%m-%d %H:%M:%S')" "$*"

  if [ "$uninstall" = 1 ]; then uninstall_game; exit 0; fi
  check_machine
  if [ "$check_only" = 1 ]; then exit 0; fi
  if [ "$(uname -m)" != "x86_64" ]; then fail "There is no HumanityOS app for this processor yet (above)."; fi
  choose_mode
  if [ "$MODE" != play ]; then
    local free
    free="$(free_gb "$REPO_DIR")"
    if [ "$free" -lt "$DEVELOP_GB" ]; then
      warn "Only $free GB free; developing needs about $DEVELOP_GB GB (one build folder alone is 8 to 10 GB)."
    fi
  fi
  ask_questions
  system_packages
  install_game
  if [ "$MODE" != play ]; then
    install_code
    project_tools
  fi
  finish
}

# Run only when executed, so the tests can source this file and call its functions one by one.
if [ "${BASH_SOURCE[0]}" = "$0" ]; then main "$@"; fi
