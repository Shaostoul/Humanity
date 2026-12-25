# Auto-Updater Testing Checklist

*Checked against the code 2026-12-16 (`src/updater.rs`, the `updates.*` words in
`data/i18n/en.json`): rewritten, because the old list predated the signed manifest, the changed-files
download and Install by itself. Steps 6 and 7 again 2026-12-23: the program is in two parts on Windows
([updater.md](../design/updater.md)).*

Before every release, on the desktop app, verify:

1. [ ] Settings > Updates shows "This version: v..." with the version you are running.
2. [ ] "Check now" finds the new version.
3. [ ] With "Install by itself (recommended)" on (the default), the download starts by itself;
       with it off, "Download" starts it. The progress bar moves.
4. [ ] The page then says the new version "is downloaded, checked and in place", and offers
       "Restart to apply". Checked means every byte matched the release's signed manifest
       ([release-signing.md](../admin/release-signing.md)).
5. [ ] After "Restart to apply" (or the next start), the title bar and Settings > Updates show
       the new version.
6. [ ] On Windows, `%APPDATA%\HumanityOS\program` holds two versions, `HumanityOS-<version>-<8 letters>.dll`,
       and `program.json` names the new one and, as `before`, the old one. The exe itself is not touched.
       (Updating from v0.1598.0 or older, the first time: `HumanityOS.exe.old` sits next to the exe, and
       `program` holds one version.) On Linux and macOS the version before sits next to the program, its name
       ending in `.old`.
7. [ ] The debug console (F12) shows the updater's lines, which start with "Updater:".

Common failures:

- "The new version could not be downloaded": the connection dropped; "Try again" continues where
  it stopped.
- A release whose manifest or signature does not check is refused, and nothing is replaced.
- Same version after a restart: the new one was not put in place; the debug console says why.
- "The files that changed with it (pages, models, sounds) could not be downloaded": the program
  updated, the data files stay as they were until a later update.
