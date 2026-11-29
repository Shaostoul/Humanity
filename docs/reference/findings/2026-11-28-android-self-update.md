# Can the phone app install its own update without the person confirming it?

**Research date: 2026-11-28.** Every source below was read on that day. Android's rules for this
change with each Android version (the reference says so itself), so re-read the sources before
relying on this after a new Android release.

**Corrected 2026-11-28, the same day, before this finding was merged** (the batch critic): the
first draft's quotations of the reference printed link targets ("Q or higher on Android S (S)",
"InstallSourceInfo#getUpdateOwnerPackageName()") where a reader of the page sees link text ("API 29
or higher on Android S (API 31)", "The update owner"). Every quotation below was taken again from
the pages' own HTML, link text as shown, and each source now carries its "Last updated" date. Two
sources were added the same day: the metered-network call (finding 7) and the foreground-service
start exemptions (finding 8).

**Not legal advice, and not a lawyer's reading.** This is a platform holder's rule (Google's, for
Android), researched from Google's own developer reference so the project builds within it and can
say plainly where it stops.

## The question

May an app installed outside Google Play (HumanityOS's APK, first installed by tapping it in a
browser or the Files app) install a newer version of itself without Android asking the person to
confirm, and under exactly which conditions?

## The short answer

**Yes, on Android 12 (API level 31) and later, for an update of itself, when the app asks for it
and meets every condition Android lists; never for the first install, and never in a way the
person cannot switch off.** The conditions, all at once:

- the app holds `REQUEST_INSTALL_PACKAGES` and the person has allowed HumanityOS to install apps
  (Android's "Install unknown apps" switch for HumanityOS, which only the person can turn on);
- the app declares `UPDATE_PACKAGES_WITHOUT_USER_ACTION` (a normal permission, granted at install);
- the install session asks for it (`setRequireUserAction(USER_ACTION_NOT_REQUIRED)`);
- the APK being installed targets a recent enough Android version (a floor that rises each year;
  our `TARGET_SDK` of 35 meets every floor the reference lists, through Android "C");
- the installer is the app's update owner or installer of record, **or is updating itself**.

Android may still ask. The reference tells every installer to be ready for it ("Session owners
should always be prepared to handle PackageInstaller.STATUS_PENDING_USER_ACTION."), and it does not
say outright whether "updating itself" skips the installer-of-record check for an app that was first
installed by a browser. So the app must treat "Android asked anyway" as normal, and say so on the
screen as Android's rule.

**What stays the person's, always:** the very first install; turning on "Install unknown apps" for
HumanityOS; confirming any update on Android 11 and older; confirming whenever Android decides to
ask; and the choice to have updates install by themselves at all (on by default in the app, the
operator's decision the same day; the person can switch to asking).

**What Android does after a self-update:** it ends the app's process to replace it. Nothing in the
reference says it opens the app again, and Android's background-start rules (finding 6) do not let
an app reopen itself from the background, so the app is designed to install only when the person
is not using it and to say "Updated to v..." the next time it is opened.

## The findings

### 1. The conditions for no confirmation (setRequireUserAction)

Source: Android Developers reference, `PackageInstaller.SessionParams`, method
`setRequireUserAction(int)`,
<https://developer.android.com/reference/android/content/pm/PackageInstaller.SessionParams#setRequireUserAction(int)>.
Page "Last updated 2026-08-03 UTC"; the method is "Added in API level 31". Read 2026-11-28.

> "For installers that have been granted the REQUEST_INSTALL_PACKAGES permission, user action will
> not be required when all of the following conditions are met:"

The conditions, quoted as the page shows them (each list item is its own quotation):

> "requireUserAction is set to USER_ACTION_NOT_REQUIRED."

> "The app being installed targets:" "API 29 or higher on Android S (API 31)" "API 30 or higher on
> Android T (API 33)" "API 31 or higher on Android U (API 34)" "API 33 or higher on Android V (API
> 35)" "API 34 or higher on Android B (API 36)" "API 35 or higher on Android C (API 37)"

> "The installer is:" "The update owner of an existing version of the app (in other words, this
> install session is an app update) if the update ownership enforcement is enabled." "The installer
> of record of an existing version of the app (in other words, this install session is an app
> update) if the update ownership enforcement isn't enabled." "Updating itself."

> "The installer declares the UPDATE_PACKAGES_WITHOUT_USER_ACTION permission."

> "Note: The target API level requirement will advance in future Android versions. Session owners
> should always be prepared to handle PackageInstaller.STATUS_PENDING_USER_ACTION."

And the default, which is why the app must ask for it explicitly:

> "When unspecified for installers using the REQUEST_INSTALL_PACKAGES permission will behave as if
> set to USER_ACTION_REQUIRED, and USER_ACTION_NOT_REQUIRED otherwise."

The constant itself (same page): "Added in API level 31", "This value is passed by the installer
to SessionParams.setRequireUserAction(int) to indicate that user action is not required for this
install."

What it means: Android 12 is "Android S (API 31)". On Android 11 and older the method does not
exist, so every update asks. Our APK's target, 35 (android/build-apk.sh `TARGET_SDK`), meets every
listed floor, the highest being "API 35 or higher on Android C (API 37)".

### 2. The permission that allows asking for it

Source: Android Developers reference, `Manifest.permission`,
<https://developer.android.com/reference/android/Manifest.permission#UPDATE_PACKAGES_WITHOUT_USER_ACTION>.
Page "Last updated 2026-10-09 UTC". Read 2026-11-28.

> "Allows an application to indicate via PackageInstaller.SessionParams.setRequireUserAction(int)
> that user action should not be required for an app update."
> "Protection level: normal"

"Added in API level 31". A normal permission is granted when the app is installed; the person is
not asked. It allows only the request; the conditions in finding 1 still decide.

### 3. The permission to install at all, and the person's switch

Same page, `REQUEST_INSTALL_PACKAGES`, "Added in API level 23":

> "Allows an application to request installing packages. Apps targeting APIs greater than 25 must
> hold this permission in order to use Intent.ACTION_INSTALL_PACKAGE."

Source: Android Developers reference, `PackageManager#canRequestPackageInstalls()`,
<https://developer.android.com/reference/android/content/pm/PackageManager#canRequestPackageInstalls()>.
Page "Last updated 2026-11-21 UTC"; "Added in API level 26". Read 2026-11-28.

> "Starting from Android O, the user can explicitly choose what external sources they trust to
> install apps on the device. If this API returns false, the install request will be blocked by the
> package installer and a dialog will be shown to the user with an option to launch settings to
> change their preference."

What it means: the "Install unknown apps" switch for HumanityOS is the person's choice. While it is
off, no install proceeds without the person: Android shows its own dialog. The app checks
`canRequestPackageInstalls()` before an install without asking and, when it is false, asks the
person instead and says why.

### 4. What the session API reports, and what to do when the person is needed

Source: Android Developers reference, `PackageInstaller`,
<https://developer.android.com/reference/android/content/pm/PackageInstaller>. Page "Last updated
2026-08-03 UTC". Read 2026-11-28.

The class overview:

> "Once the session is created, the installer can stream one or more APKs into place until it
> decides to either commit or destroy the session. Committing may require user intervention to
> complete the installation, unless the caller falls into one of the following categories, in which
> case the installation will complete automatically."

`STATUS_PENDING_USER_ACTION`, "Added in API level 21":

> "User action is currently required to proceed. You can launch the intent activity described by
> Intent.EXTRA_INTENT to involve the user and continue."

> "You may choose to immediately launch the intent if the user is actively using your app.
> Otherwise, you should use a notification to guide the user back into your app before launching."

`STATUS_FAILURE_ABORTED`: "The operation failed because it was actively aborted. For example, the
user actively declined requested permissions, or the session was abandoned."

`STATUS_FAILURE_BLOCKED`: "The operation failed because it was blocked. For example, a device
policy may be blocking the operation, a package verifier may have blocked the operation, or the app
may be required for core system operation."

`EXTRA_STATUS`: "Will be one of STATUS_PENDING_USER_ACTION, STATUS_SUCCESS, STATUS_FAILURE,
STATUS_FAILURE_ABORTED, STATUS_FAILURE_BLOCKED, STATUS_FAILURE_CONFLICT,
STATUS_FAILURE_INCOMPATIBLE, STATUS_FAILURE_INVALID, STATUS_FAILURE_STORAGE, or
STATUS_FAILURE_TIMEOUT."

What it means: when the person tapped Install (they are using the app), the app starts the
confirmation Android hands back. When an install without asking was started while the person was
away and Android asks anyway, the app does not pop Android's window up over whatever they are doing;
it drops that session and asks on its own line the next time they open it.

### 5. An earlier finding this one does not change

`ACTION_INSTALL_PACKAGE`, which the first rung did not use either, has been deprecated since
Android 10 in favour of the session API; rung A2 used `ACTION_VIEW` until 2026-11-28 (the design
record: docs/design/platforms.md, rung A2). Only the session API can ask for no confirmation, which
is why the hand-off moved to it.

### 6. Reopening the app after it replaced itself: not allowed from the background

Source: Android Developers, "Restrictions on starting activities from the background",
<https://developer.android.com/guide/components/activities/background-starts>. Page "Last updated
2026-05-18 UTC". Read 2026-11-28.

> "Since Android 10 (API level 29), the platform has placed restrictions on when apps can start
> activities from the background."

Its list of exceptions ("An app can start an activity from the background if one of the following
conditions is met") names a visible window, the input method, "a PendingIntent that was sent by the
system (for example, from a notification tap)", `SYSTEM_ALERT_WINDOW`,
`START_ACTIVITIES_FROM_BACKGROUND`, a bound privileged service, the launcher, and core telephony. A
package-replaced broadcast is not among them.

What it means: after an update replaces the app, a broadcast receiver of ours could run, but may not
open the app's window. Whether the session's status `PendingIntent` (sent by the system's package
installer) would count as "sent by the system" is not said, and the same page adds opt-in rules for
apps targeting API 34 and 35 that make it less likely; the project does not rely on it.

### 7. Telling mobile data from Wi-Fi before a large download

Source: Android Developers reference, `ConnectivityManager#isActiveNetworkMetered()`,
<https://developer.android.com/reference/android/net/ConnectivityManager#isActiveNetworkMetered()>.
Page "Last updated 2026-08-03 UTC"; "Added in API level 16". Read 2026-11-28.

> "Returns if the currently active data network is metered. A network is classified as metered when
> the user is sensitive to heavy data usage on that connection due to monetary costs, data
> limitations or battery/performance issues. You should check this before doing large data
> transfers, and warn the user or delay the operation until another network is available."

> "Requires Manifest.permission.ACCESS_NETWORK_STATE"

> "Returns boolean true if large transfers should be avoided, otherwise false."

What it means: the APK is about 170 MB (169,035,979 bytes for v0.1574.0, read from the release on
2026-11-28; the eight releases from 2026-11-21 to 2026-11-29 were 168 to 169 MB each). An install by
itself asks this before it downloads on its own, and on a metered network waits (the line offers the
update with its size and Download) unless the person allowed mobile data. `ACCESS_NETWORK_STATE` is
a normal permission, granted at install.

### 8. Starting the stay-connected service again after the update: allowed, and not useful

Source: Android Developers, "Restrictions on starting a foreground service from the background",
<https://developer.android.com/develop/background-work/services/fgs/restrictions-bg-start>. Page
"Last updated 2026-11-16 UTC". Read 2026-11-28.

Under "Exemptions from background start restrictions": "In the following situations, your app can
start foreground services even while your app runs in the background:", among them:

> "After the device reboots and receives the ACTION_BOOT_COMPLETED, ACTION_LOCKED_BOOT_COMPLETED, or
> ACTION_MY_PACKAGE_REPLACED intent action in a broadcast receiver."

What it means: a receiver for `ACTION_MY_PACKAGE_REPLACED` may start the stay-connected service
(ChatService) again after an update. It is not built, because the service only keeps the process
alive: the chat connection is the app's own Rust, which runs only with the app's activity, and a
receiver does not start the activity (finding 6). A service started that way would show "staying
connected" with nothing connected. Instead, an install by itself posts a notice just before it is
handed over ("Staying connected stops while it updates. Open HumanityOS again to stay connected."),
and Settings, Updates says so in its note.

## What is still unknown, and what would settle it

- **Whether "Updating itself" holds for an app first installed by a browser.** The reference lists
  it as its own case beside the installer-of-record cases, which reads as yes, but does not say so
  in words. Settled by one test on a real phone (Android 12 or later): install a release with
  "Install by itself" on, leave the app, and see whether the next release installs without a
  question. Cost: one release and a few minutes on the operator's OnePlus 9 Pro (Android 14).
- **Whether a phone maker's Android asks anyway.** Some makers add their own install prompts or
  scanners. The same test on each maker's phone settles it; the app handles a question either way.
- **Whether Play Protect scans an update installed this way and can block it.** `STATUS_FAILURE_BLOCKED`
  covers "a package verifier"; the app says so in words if it happens. Settled only by seeing it.
- **Whether the system's status `PendingIntent` could reopen the app after the update.** Settled by
  an experiment on a phone; not needed, since the app installs only while the person is away.
- **Whether the app still runs a minute after the person leaves it.** Android's cached-app freezer
  may stop a background process without a foreground service (Stay connected off, the default) well
  before then, so the install by itself may in practice happen only when the screen turns off with
  the app open. Settled on the phone: leave the app with Home and see whether a waiting update
  installs within a few minutes, with Stay connected off and on.

## Sources we could not reach

- The full `Manifest.permission` page in one read: it is over 290,000 characters, so the entries
  were read in parts; nothing was missing.
- AOSP's source for the "updating itself" check (PackageInstallerSession) was not read; it would
  settle the first open question without a phone, but its code changes per release and the
  reference is the published rule.

## What it means for this project

**Certain** (from the quotations above):

- The first install of HumanityOS always needs the person, and so does the "Install unknown apps"
  switch for HumanityOS.
- On Android 11 and older every update asks the person.
- On Android 12 and later an update may install without a question only with
  `UPDATE_PACKAGES_WITHOUT_USER_ACTION` declared, `USER_ACTION_NOT_REQUIRED` asked for, a target of
  at least the year's floor (35 meets them all today), and "Install unknown apps" allowed.
- Android may still ask, and the app must handle that.
- An app cannot reopen its own window from the background after it was replaced.

**Judgement calls** (the project's, open to disagreement):

- On by default: "Install by itself" is the default and the person can switch to "Ask me first" in
  Settings, Updates. This is the operator's decision (2026-11-28, his words: "I feel like
  auto-update should be default on to protect users."), made after this finding's first draft
  proposed the opposite (off by default, the person opening it up). Nothing in Android's rules
  decides it either way.
- Install only while the person is away, since Android ends the app to replace it and does not open
  it again: a minute after they leave the app, or at once with the screen off; never while they had
  a text box with the keyboard or words typed and not yet sent; and the APK is streamed into the
  session first and handed over only if they are still away (the batch critic, 2026-11-28).
- Download on its own only on an unmetered network (finding 7), with a choice, off by default, to
  allow mobile data. The operator, 2026-11-28: "Good call. Default to install by itself, with the
  option to auto download on wifi, and for people with unlimited data they can have it auto-update
  on mobile data."
- Read the release's signed manifest before any install, asked or not: when it lists the APK,
  Android is handed only the bytes with the hash it names, in either mode, and other bytes are
  refused (a generic Android confirmation is no protection against a swapped file); a manifest that
  does not check out is refused; only a release with no manifest, or one that does not list the APK,
  is installed by asking without a hash, and the line says which, and that only Android's
  same-key check then protects the person. The manifest records the APK that is on the release when the
  manifest is made and signed, so it protects against a file swapped after that, not against one
  replaced before it. Once the phone has seen a signed manifest listing the APK, a release without
  one is treated as suspect (never by itself, warned before any asked install); this was the
  orchestrator's call on the batch critic's third look, not the operator's, and he may overrule it.
- Leave alone, at start, an install session the app already handed to Android (committed): it may
  be waiting for the person's confirmation. `PackageInstaller.SessionInfo.isCommitted()` tells a
  committed session apart; the reference marks it "Added in API level 29" (read 2026-11-28 at
  https://developer.android.com/reference/android/content/pm/PackageInstaller.SessionInfo), so on
  Android 8 and 9 (the app's minimum is API 26) no leftover session is touched.
- When Android asks anyway, the line says it is Android's rule (Google's, the platform holder's),
  per CLAUDE.md "Saying what we will not build, and why".

**Not legal advice.** This is a reading of a platform holder's published developer reference on
2026-11-28, for building within it.
