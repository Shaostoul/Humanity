# Install HumanityOS on Linux, starting from nothing

**Checked against the code 2026-12-16** (`scripts/install-linux.sh`, and Linux Mint's own
installation guide as read that day; checked again against the script on main later that day:
its questions, flags, folders, log file, messages and sizes match this page). This guide is for people who have never used Linux. It
starts on a Windows PC and ends with HumanityOS in your menu. If you choose, it also sets you up to
build and change HumanityOS yourself. The same guide and the same one line serve everyone,
the project's own developers included.

You will:

1. back up what you want to keep;
2. make a USB stick that installs Linux;
3. start the computer from it and install Linux Mint;
4. paste one line into Linux, which installs HumanityOS (and, if you choose, everything for
   developing it);
5. play.

Read this on another device while you work, such as your phone. It is in the Library:
[united-humanity.us/library#install-linux](https://united-humanity.us/library#install-linux).

## What you need

- **A computer with a 64-bit Intel or AMD processor.** Linux Mint's guide says a computer made
  after 2007 probably has one. The HumanityOS app is built for these processors only so far. Some
  computers use an ARM processor instead, such as a Raspberry Pi or a laptop with a Snapdragon
  chip. On those, use the website in a browser.
- **For the 3D world, a graphics card with a working driver.** The app's pages work on any
  computer. If the 3D world cannot run on yours, the app says so on the screen.
- **A USB stick you can erase.** 8 GB or more is a safe size.
- **An internet connection.** Linux Mint is a download of a few GB. The game is about 140 MB to start with, then about 610 MB more
  for its world, which comes by itself while you use the rest.
  Developing adds about 1.1 GB of code, plus the tools.
- **Free disk space:** about 3 GB to play. About 25 GB to develop, because one build folder
  alone takes 8 to 10 GB.
- **Time.** Set aside an afternoon the first time.

## Part 1. Back up first, and decide about Windows

- **The simple way of installing erases the whole disk, Windows included.** Linux Mint's guide
  says to have a backup of anything you want to keep. So copy your files to another drive or
  to cloud storage before you start.
- **Keeping Windows as well (dual boot) is possible, but harder.** The installer cannot shrink
  Windows to make room. You shrink it yourself first, with the GParted program on the stick,
  then use the installer's manual partitioning. Linux Mint's guide covers it, and says installing
  Windows first is easier. For a first time, a spare computer or a second disk is simplest.
- **If Windows uses BitLocker drive encryption,** write down its recovery key before you
  change anything. A change to how the computer starts can make Windows ask for it.

## Part 2. Make the install stick (on your Windows PC)

1. **Download Linux Mint** from [linuxmint.com/download.php](https://www.linuxmint.com/download.php).
   Pick the version marked *Recommended* (on 2026-12-16 that is Linux Mint 22.3 "Zena"), never one
   marked BETA. Pick the **Cinnamon** edition: Linux Mint's guide says to start with Cinnamon if
   you are unsure. Choose a download mirror near you. The file you get ends in `.iso`.
2. **Optional: check the download** is genuine, as the
   [Linux Mint guide's verify page](https://linuxmint-installation-guide.readthedocs.io/en/latest/verify.html)
   shows.
3. **Write it to the stick with Etcher,** the program Linux Mint's guide names. Download Etcher,
   install it and open it. Click *Select image* and pick the `.iso`. Click *Select drive* and pick
   the USB stick. Check twice that it is the stick: everything on it will be erased. Then click
   *Flash!*.

## Part 3. Start the computer from the stick

1. Plug the stick into the computer that will run Linux, and restart it.
2. As it starts, **tap the boot menu key** again and again. Which key depends on the maker:
   Linux Mint's guide lists Escape, F1, F2, F8, F10, F11, F12 and Delete (on a Mac, Option). The
   first screen often shows it.
3. Choose the USB stick and press Enter. Linux Mint starts from the stick. Nothing on your disk
   changes yet, so you can look around first.

If the screen freezes or stays black, restart and choose **compatibility mode** in the stick's
first menu. If the computer says "Secure Boot Violation", Linux Mint's
[EFI page](https://linuxmint-installation-guide.readthedocs.io/en/latest/efi.html) says what to do.

## Part 4. Install Linux Mint

1. Double-click **Install Linux Mint** on the desktop.
2. Choose your language and keyboard. Connect to your Wi-Fi when it asks. If it offers to install
   multimedia codecs, tick it. (You can do that later too: Menu > Sound & Video > Install
   Multimedia Codecs.)
3. For the installation type, choose the one that **erases the disk and installs Linux Mint**,
   once Part 1 is done. Use the manual choice only if you are keeping Windows (Part 1).
4. Enter your name, a name for the computer, a user name (small letters) and a **password**.
   Remember this password: Linux asks for it whenever something is installed.
5. Click Install and wait. When it is done, click Restart, and take the stick out when it says to.

The screens change a little between versions. Linux Mint's own
[installation guide](https://linuxmint-installation-guide.readthedocs.io/en/latest/install.html)
shows each one.

## Part 5. The first start

1. Sign in with your password. A Welcome Screen opens; you can close it.
2. **Install the updates.** Open the Update Manager (the shield in the corner of the screen, or
   Menu, then type "update"), and install what it lists. Restart if it says so.
3. **An NVIDIA graphics card needs its driver.** Menu > Administration > Driver Manager. Choose
   the NVIDIA driver it recommends, click Apply Changes, then restart. (A GeForce GTX 10 card needs
   the 580 series: NVIDIA's newer drivers dropped those cards.) AMD and Intel graphics need nothing:
   their drivers come with Linux.
4. **Optional, and recommended by Linux Mint: a system snapshot.** Menu > Administration >
   Timeshift. It can put the system back the way it was if an update ever goes wrong.

## Part 6. Install HumanityOS, with one line

1. **Open the Terminal**: open the Menu, type `terminal`, and press Enter (or press Ctrl+Alt+T). It
   is a window where you type commands.
2. **Copy this line.** Open this page on the same computer to copy it, in Firefox, which comes
   with Linux Mint:
   ```
   wget -qO install-linux.sh https://united-humanity.us/install-linux.sh && bash install-linux.sh
   ```
3. **Paste it into the Terminal** with **Ctrl+Shift+V** (Ctrl+V alone does not paste there), or
   right-click and choose Paste. Then press Enter.
4. **Answer its questions.**
   - *What would you like to set up?* Type `1` to play, or `2` to play and develop, then press
     Enter.
   - If you chose to develop: your name and email for the changes you make (both become public
     on GitHub; press Enter to skip), and whether to install Claude Code, an AI helper. It is
     optional: press Enter for no.
   - **Your password.** Nothing appears while you type it, not even dots. That is normal: type it
     and press Enter.
5. **Then it works by itself.** Wait until it prints `== Done`. Every step says what it is doing,
   and everything it prints is also saved in `humanityos-install.log` in your Home folder.

What it does, in order:

1. Says what your computer has: the processor, memory, free disk and graphics. It warns you if
   something will not work, such as a missing graphics driver.
2. Asks its questions, all at once, so you can leave it running.
3. Installs the system packages the game needs, plus the development tools if you chose them
   (among them Node.js 26 and the GitHub CLI, `gh`). This is the only part that uses your
   password.
4. Downloads the newest HumanityOS (about 140 MB; the game's world comes by itself once it runs) from the project's own server and installs it in
   a folder named `Games/HumanityOS` in your Home folder. Then it adds HumanityOS to your menu.
5. To develop, it also downloads the code into a folder named `Humanity` in your Home folder.
6. It installs Rust, the language HumanityOS is written in, at the exact version the code asks for.
7. It installs the project's own tools: `just`, the build slot, the checks that run before you
   commit, and an hourly cleaner for old build folders. If you said yes, it installs Claude Code too.

It never signs in to anything for you. If you run it again, it skips what is already done.

## Part 7. Play

Open the Menu and choose **HumanityOS** (under Games). The first time, it makes your identity and
shows your 24-word recovery phrase: write it on paper and keep it safe. What comes next:
[Getting started](/library#getting-started).

## If you chose to develop

1. **Open a new Terminal window,** so it finds the tools just installed.
2. **Sign in to GitHub,** where the code lives: type `gh auth login` and press Enter. Choose
   GitHub.com, then HTTPS, then signing in with a web browser. Then type `gh auth setup-git`.
   (You need a GitHub account; making one is free.)
3. **Check that everything is there:** `cd ~/Humanity`, then `just doctor`. It lists one line per
   thing development needs, with the fix under anything missing. It changes nothing.
4. **Build and run it yourself:** [the first build](/library#first-build-and-run), then
   the rest of the [contributor path](https://github.com/Shaostoul/Humanity/blob/main/docs/contributor/README.md). Read the two warnings in
   [Setting up Linux](/library#setup-linux), "Two facts that bite newcomers", before you
   change any code.

## Updating, and removing

- **Update:** run the same line again (Part 6). It installs a newer release when there is one. The
  one you had is kept in `Games/HumanityOS.previous`, with anything you changed in its files.
- **Remove the game:** in the Terminal, `bash install-linux.sh --uninstall`. It removes the game
  and its menu entry, and keeps your own data.
- **Where things are:** the game in `~/Games/HumanityOS`; your own data (identity, saves,
  settings) in `~/.local/share/HumanityOS`; the code in `~/Humanity`. `~` means your Home folder.
  A folder whose name starts with a dot is hidden: in the Files window, Ctrl+H shows it.
- **Only look, change nothing:** `bash install-linux.sh --check` says what your computer has.

## If something goes wrong

| What you see | What to do |
|---|---|
| `Sorry, try again.` after typing your password | It was typed wrong. Type it again. Nothing appears while you type: that is normal |
| `wget: command not found` | Type `sudo apt install wget`, press Enter, then paste the line again |
| A line starting `STOPPED:` | It says what went wrong and what to do. Then run the line again |
| `There is no HumanityOS app for this processor yet` | The computer has an ARM processor (What you need). Use the website |
| The game opens, but the 3D world does not | The graphics driver (Part 5, step 3). The game says on the screen what it needs |
| HumanityOS is not in the menu | Sign out and back in |
| Anything else | Ask on the website's Chat, or report it on its Bugs page, with `humanityos-install.log` from your Home folder |

## Other kinds of Linux

- **Ubuntu and Debian** work the same way, with the same line. On Ubuntu, the graphics driver is
  in Software & Updates, on the Additional Drivers tab.
- **Any other 64-bit Linux** (Fedora, Arch and the rest): `bash install-linux.sh --play`
  installs the game in your Home folder. It needs only `curl` or `wget`, and the system's own
  graphics driver. Developing needs the packages
  [Setting up Linux](/library#setup-linux) lists, under your system's names for them.
- **Steam Deck:** from the STEAM menu choose Power, then Switch to Desktop. Open Konsole (the
  terminal) from the application menu, paste the line with Ctrl+Shift+V and answer 1. No password
  is asked: the Deck's system packages are not touched. Then, in Steam, "Add a Non-Steam Game" and
  pick HumanityOS to start it from Game Mode. Valve's documents say this should work; it has not
  been tried on a Deck yet. If it says `wget: command not found`, this line does the same with
  curl: `curl -fsSLo install-linux.sh https://united-humanity.us/install-linux.sh && bash install-linux.sh`
- **Chromebook with an Intel or AMD processor:** turn Linux on in Settings, open its Terminal, and
  use the line, answering 1. Google supports no graphics acceleration for Linux apps, so the app
  opens its pages and the 3D world cannot run there. On any Chromebook, the website works in
  Chrome.
- **Every other device**, with what works on each and what does not: the device guides in
  [Getting started](/library#getting-started).

The project's own development laptop adds `--dev-box` to the line's last command (an SSH server,
awake with the lid closed, Claude Code): [linux-dev-box.md](https://github.com/Shaostoul/Humanity/blob/main/docs/ai/linux-dev-box.md).
