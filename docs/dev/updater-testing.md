# Auto-Updater Testing Checklist

*Checked against the code 2026-12-16 (`src/updater.rs`, the `updates.*` words in
`data/i18n/en.json`): rewritten, because the old list predated the signed manifest, the changed-files
download and Install by itself.*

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
6. [ ] On Windows, `HumanityOS.exe.old` sits next to the exe (the running exe is renamed, then
       the new one takes its name).
7. [ ] The debug console (F12) shows the updater's lines, such as
       "Updater: renaming running exe to .old".

Common failures:

- "The new version could not be downloaded": the connection dropped; "Try again" continues where
  it stopped.
- A release whose manifest or signature does not check is refused, and nothing is replaced.
- Same version after a restart: the rename failed; the debug console says why.
- "The files that changed with it (pages, models, sounds) could not be downloaded": the program
  updated, the data files stay as they were until a later update.
