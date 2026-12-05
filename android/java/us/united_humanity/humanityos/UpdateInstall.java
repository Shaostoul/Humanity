// The phone app updates itself (2026-11-27; src/updater/phone.rs, docs/design/platforms.md rung A2,
// android/README.md "Updating"). The app notices a new release, downloads its APK inside the app,
// checks it against the SHA-256 checksum the release workflow publishes beside it, and hands it here;
// this class gives it to Android's installer.
//
// SINCE 2026-11-28 THROUGH A PACKAGEINSTALLER SESSION, and by itself unless the person chose to be
// asked (Settings, Updates: "Install by itself" is the default, "Ask me first" the other choice;
// docs/reference/findings/2026-11-28-android-self-update.md).
// The operator asked that day what it would take for the phone app to update without downloading the
// APK by hand every time. Until then the update went to Android's installer as ACTION_VIEW over a
// content provider of our own, which always asks the person. Only a session can ask Android for no
// question (SessionParams.setRequireUserAction, API 31), so the hand-off is a session now, for both
// choices, and the provider is gone: a session reads nothing through a content:// address, the APK is
// streamed into it from the app's own `updates` folder.
//
// WHAT ANDROID ALLOWS (the finding quotes Google's reference): on Android 12 (API 31) and later an
// update of the app itself installs without a question when the app declares
// UPDATE_PACKAGES_WITHOUT_USER_ACTION (AndroidManifest.xml), holds REQUEST_INSTALL_PACKAGES with the
// person's "Install unknown apps" switch on for HumanityOS, asks for USER_ACTION_NOT_REQUIRED, and the
// APK targets a recent enough Android (android/build-apk.sh TARGET_SDK, 35, meets every floor listed).
// Android may still ask; the reference says to be ready for it. The very first install, the switch,
// and every update on Android 11 and older are always the person's.
//
// STAGE, THEN COMMIT (the batch critic, 2026-11-28): stage() streams the APK into a session and stops;
// the app checks again that the person is still away (an install by itself) before commit() hands it
// to Android, and abandon() drops it when they came back, since Android ends the app to replace it.
// An install by itself also hands in the SHA-256 the release's signed manifest names for the APK
// (src/updater/phone.rs `vet`), and stage() hashes the bytes as it streams them into the
// session and refuses any others: what Android installs without asking is exactly what the signed
// manifest lists, whatever happened to the file on the phone in between.
//
// THE ANSWER comes back to this class as a broadcast (the receiver AndroidManifest.xml declares, not
// exported: the system sends it through our own PendingIntent). STATUS_PENDING_USER_ACTION: when the
// person tapped Install (they are using the app) the confirmation Android handed back is started, as
// before; when the install was by itself (started while they were away), it is not popped up over
// whatever they are doing (the reference's own advice) but the session is dropped and the app asks on
// its line the next time they open it. A failure is kept, by a word the Rust side turns into a
// sentence (src/updater/phone.rs `parse_answer`), for the app's thread to take (take()). Success is
// seldom seen: to replace the app, Android ends this process, and it does not open the app again
// (Android 10 and later let no app open its window from the background), so the next start says
// "Updated to" instead (src/updater/phone.rs `take_updated`).
//
// THE UPDATE APK'S CERTIFICATE (2026-12-04, BUG-460): before a smaller update fetches the files the
// update APK's own data manifest lists, inspect() has Android's APK verifier confirm the update APK is
// signed with the installed app's certificate, and reads that manifest out of it (its comment says why
// that is no more trust than the whole APK already gets).
//
// Two questions for the updater ride here too: whether the network is metered (mobile data: an
// install by itself downloads on its own only on an unmetered one unless the person allowed mobile
// data) and whether the screen is on (with it off, an install by itself need not wait).
//
// The folder's name and the words below are also written in src/updater/phone.rs, whose tests read
// this file and fail when they disagree; the signatures Rust calls are listed in
// crates/humanity-core/src/platform/android_java.rs, whose test reads this file too.
package us.united_humanity.humanityos;

import android.app.Activity;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.pm.PackageInfo;
import android.content.pm.PackageInstaller;
import android.content.pm.PackageManager;
import android.content.pm.Signature;
import android.net.ConnectivityManager;
import android.os.BatteryManager;
import android.os.Build;
import android.os.PowerManager;
import android.util.Log;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.security.NoSuchAlgorithmException;
import java.util.Arrays;
import java.util.HashSet;
import java.util.zip.ZipEntry;
import java.util.zip.ZipFile;

public final class UpdateInstall extends BroadcastReceiver {
    // The folder inside the app's own files folder (getFilesDir(), the HOME src/android.rs sets)
    // where src/updater/phone.rs puts a downloaded, checked update.
    static final String FOLDER = "updates";
    // What stage() answers when an install by itself cannot go on without the person, so the app
    // asks them instead and says why (src/updater/phone.rs reads these words): they have not allowed
    // HumanityOS to install apps yet, or this Android (11 or older) has no install without asking.
    static final String NEEDS_ALLOW = "needs-person:allow";
    static final String NEEDS_NEWER_ANDROID = "needs-person:android";
    // stage()'s answer when the bytes are not the ones the release's signed manifest names, then what
    // they are: a refusal (src/updater/phone.rs deletes the file and offers nothing to install).
    static final String NOT_SIGNED = "refused:not-signed:";
    // inspect()'s answers (src/updater/phone.rs reads these words): the update APK is signed with the
    // installed app's certificate (then its version name and the data manifest it carries), or not.
    static final String SAME_KEY = "same-key";
    static final String OTHER_KEY = "other-key";
    // Where the update APK carries the release's data manifest (android/build-apk.sh step 3c,
    // src/updater/data_sync.rs DATA_MANIFEST_IN_APK), and the most of it that is read.
    static final String MANIFEST_ENTRY = "assets/data-manifest.json";
    private static final int MANIFEST_MAX_BYTES = 16 * 1024 * 1024;
    // The extra on our own status intent saying the session was by itself.
    private static final String BY_ITSELF = "us.united_humanity.humanityos.BY_ITSELF";
    private static final String TAG = "HumanityOS";

    private static final Object LOCK = new Object();
    // The session streamed and waiting for commit() or abandon(), and whether it is by itself.
    private static int staged = -1;
    private static boolean stagedByItself;
    // The session handed to Android last: an answer about any other (one dropped before it) is old
    // news and is not reported.
    private static int current = -1;
    // Android's latest answer about it, until the app takes it: "confirm" (an install by itself that
    // Android wanted the person for), "declined" (the person said no in Android's window), or
    // "failed", then a word for why (failureWord) and Android's own message. Null while none waits.
    private static String[] outcome;

    // Stream the update `name` into a new session, without committing it: by itself (no question,
    // where Android allows it) or asking the person. `sha256` is the hash the release's signed
    // manifest names whenever such a manifest lists the APK, in either mode, and other bytes are
    // refused (NOT_SIGNED); it is empty only when asking for a release with no signed manifest
    // listing the APK (or, since 2026-12-04, the update APK, whose certificate inspect() checked when it
    // was downloaded), and an install by itself never goes without it. Returns "" once staged,
    // NEEDS_ALLOW or NEEDS_NEWER_ANDROID when an install by itself needs the person, NOT_SIGNED,
    // otherwise why not. Called on a thread of the app's own (src/updater.rs), never Android's UI
    // thread: it streams the APK, about 170 MB, into the session.
    public static String stage(final Activity from, final String name, final boolean byItself, final String sha256) {
        if (!safeName(name)) {
            return "not an update file: " + name;
        }
        File apk = new File(new File(from.getFilesDir(), FOLDER), name);
        if (!apk.isFile()) {
            return "missing: " + apk;
        }
        if (byItself) {
            // setRequireUserAction is API 31 (Android 12); before it every install asks.
            if (Build.VERSION.SDK_INT < 31) {
                return NEEDS_NEWER_ANDROID;
            }
            // The person's "Install unknown apps" switch for HumanityOS: off, Android blocks the
            // install and shows its own dialog, which only makes sense with the person there.
            if (!from.getPackageManager().canRequestPackageInstalls()) {
                return NEEDS_ALLOW;
            }
        }
        PackageInstaller installer = from.getPackageManager().getPackageInstaller();
        // A session left from an earlier Install (its window closed, or the app ended meanwhile) is
        // dropped first, so only one waits at a time.
        for (PackageInstaller.SessionInfo old : installer.getMySessions()) {
            try {
                installer.abandonSession(old.getSessionId());
            } catch (RuntimeException e) {
                Log.w(TAG, "update: could not drop the earlier session " + old.getSessionId() + ": " + e);
            }
        }
        synchronized (LOCK) {
            staged = -1;
        }
        PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL);
        params.setAppPackageName(from.getPackageName());
        params.setSize(apk.length());
        if (byItself) {
            params.setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED);
        }
        PackageInstaller.Session session = null;
        int id = -1;
        try {
            id = installer.createSession(params);
            session = installer.openSession(id);
            String got = copy(apk, session);
            // Only the bytes the signed manifest names, whenever it names them, in either mode (the
            // batch critic's second review: asking would otherwise have Android install a swapped
            // file on one generic confirmation); an install by itself never goes without them.
            if ((byItself || !sha256.isEmpty()) && !got.equalsIgnoreCase(sha256)) {
                session.abandon();
                return NOT_SIGNED + got;
            }
            synchronized (LOCK) {
                staged = id;
                stagedByItself = byItself;
            }
            return "";
        } catch (IOException | NoSuchAlgorithmException | RuntimeException e) {
            if (session != null) {
                try {
                    session.abandon();
                } catch (RuntimeException ignored) {
                    // Already finished with: nothing left to drop.
                }
            }
            return String.valueOf(e);
        } finally {
            if (session != null) {
                try {
                    session.close();
                } catch (RuntimeException ignored) {
                    // An abandoned session may refuse; it is gone either way.
                }
            }
        }
    }

    // INSPECT A DOWNLOADED UPDATE APK before any of the smaller update's files are fetched on its word
    // (2026-12-04, BUG-460; src/updater/data_sync.rs `Vouch`, src/updater/phone.rs `inspect`). The update
    // APK carries the release's data manifest (MANIFEST_ENTRY), the list of every file with its SHA-256;
    // this reads it out only when the update APK is signed with the very certificate the installed app
    // is signed with, and is this app. Answers {SAME_KEY, its version name, the manifest}, {OTHER_KEY,
    // why}, or {"failed", why}. The Rust side checks the version and that the manifest reads.
    //
    // WHY THE CERTIFICATE IS ENOUGH (said in full in data_sync.rs): a release with no signed manifest is
    // installed whole on the strength of this same certificate alone (Android's installer refuses an
    // update signed with another key), and the whole APK carries these very files; so a manifest inside
    // an APK signed with it is vouched for exactly as the whole APK's own files are, and grants nothing
    // the whole-APK route does not. And every data file is still checked against its SHA-256 in that
    // manifest before the app keeps it (src/updater/data_sync.rs `stage`).
    //
    // HOW ANDROID CHECKS IT: getPackageArchiveInfo with GET_SIGNING_CERTIFICATES (GET_SIGNATURES before
    // Android 9) collects the archive's certificates through Android's own APK verifier with verification
    // not skipped (AOSP's PackageManager.getPackageArchiveInfo calls collectCertificates(pkg, false /*
    // skipVerify */); read 2026-12-04 at android14-release), and APK Signature Scheme v2 and later cover
    // every byte of the zip, so an APK changed after signing, the manifest inside included, gives no
    // certificates. Its current signers must equal the installed app's exactly: a key rotated through a
    // signing lineage is not followed here, so such an update is refused and the whole APK, which Android
    // checks itself, comes instead. From this check until Android is handed it, the file stays in the
    // app's own folder, which nothing but the app writes, and Android checks the certificate again then.
    @SuppressWarnings("deprecation")
    public static String[] inspect(final Context context, final String name) {
        if (!safeName(name)) {
            return new String[] { "failed", "not an update file: " + name };
        }
        File apk = new File(new File(context.getFilesDir(), FOLDER), name);
        if (!apk.isFile()) {
            return new String[] { "failed", "missing: " + apk };
        }
        PackageManager pm = context.getPackageManager();
        int flags = Build.VERSION.SDK_INT >= 28 ? PackageManager.GET_SIGNING_CERTIFICATES : PackageManager.GET_SIGNATURES;
        PackageInfo update;
        PackageInfo installed;
        try {
            update = pm.getPackageArchiveInfo(apk.getPath(), flags);
            installed = pm.getPackageInfo(context.getPackageName(), flags);
        } catch (PackageManager.NameNotFoundException | RuntimeException e) {
            return new String[] { "failed", String.valueOf(e) };
        }
        if (update == null) {
            return new String[] { OTHER_KEY, "Android's APK verifier found no valid signature on it" };
        }
        if (!context.getPackageName().equals(update.packageName)) {
            return new String[] { OTHER_KEY, "it is the app " + update.packageName + ", not " + context.getPackageName() };
        }
        Signature[] theirs = signers(update);
        Signature[] mine = signers(installed);
        if (theirs.length == 0 || !new HashSet<Signature>(Arrays.asList(theirs)).equals(new HashSet<Signature>(Arrays.asList(mine)))) {
            return new String[] { OTHER_KEY, "signed by " + fingerprints(theirs) + ", the app installed by " + fingerprints(mine) };
        }
        try (ZipFile zip = new ZipFile(apk)) {
            ZipEntry entry = zip.getEntry(MANIFEST_ENTRY);
            if (entry == null) {
                return new String[] { "failed", "it carries no " + MANIFEST_ENTRY };
            }
            ByteArrayOutputStream bytes = new ByteArrayOutputStream();
            try (InputStream in = zip.getInputStream(entry)) {
                byte[] buf = new byte[65536];
                int n;
                while ((n = in.read(buf)) > 0) {
                    bytes.write(buf, 0, n);
                    if (bytes.size() > MANIFEST_MAX_BYTES) {
                        return new String[] { "failed", MANIFEST_ENTRY + " is larger than " + MANIFEST_MAX_BYTES + " bytes" };
                    }
                }
            }
            String version = update.versionName == null ? "" : update.versionName;
            return new String[] { SAME_KEY, version, new String(bytes.toByteArray(), StandardCharsets.UTF_8) };
        } catch (IOException | RuntimeException e) {
            return new String[] { "failed", String.valueOf(e) };
        }
    }

    // The certificates an APK's contents are signed with now (Android 9 and later
    // SigningInfo.getApkContentsSigners, not the past keys of a lineage; before, PackageInfo.signatures).
    @SuppressWarnings("deprecation")
    private static Signature[] signers(PackageInfo info) {
        Signature[] sigs;
        if (Build.VERSION.SDK_INT >= 28) {
            sigs = info.signingInfo == null ? null : info.signingInfo.getApkContentsSigners();
        } else {
            sigs = info.signatures;
        }
        return sigs == null ? new Signature[0] : sigs;
    }

    // Each certificate's SHA-256, for the log and the small line: which keys were compared.
    private static String fingerprints(Signature[] sigs) {
        StringBuilder out = new StringBuilder("[");
        for (Signature sig : sigs) {
            if (out.length() > 1) {
                out.append(", ");
            }
            try {
                out.append(hex(MessageDigest.getInstance("SHA-256").digest(sig.toByteArray())));
            } catch (NoSuchAlgorithmException e) {
                out.append("?");
            }
        }
        return out.append("]").toString();
    }

    // Bytes as lowercase hex.
    private static String hex(byte[] bytes) {
        StringBuilder out = new StringBuilder();
        for (byte b : bytes) {
            out.append(String.format("%02x", b));
        }
        return out.toString();
    }

    // Hand the staged session to Android. Returns "" once committed, otherwise why not. Quick: the
    // bytes are in the session already.
    public static String commit(final Activity from) {
        int id;
        boolean byItself;
        synchronized (LOCK) {
            id = staged;
            byItself = stagedByItself;
            staged = -1;
        }
        if (id < 0) {
            return "no update is staged";
        }
        PackageInstaller.Session session = null;
        try {
            session = from.getPackageManager().getPackageInstaller().openSession(id);
            // Explicit (our own class), so the mutable PendingIntent Android fills the status into is
            // allowed on Android 14 and later. Its request code is the session's, one per session.
            Intent status = new Intent(from, UpdateInstall.class).putExtra(BY_ITSELF, byItself);
            int flags = PendingIntent.FLAG_UPDATE_CURRENT | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
            PendingIntent answer = PendingIntent.getBroadcast(from, id, status, flags);
            synchronized (LOCK) {
                current = id;
                outcome = null;
            }
            session.commit(answer.getIntentSender());
            return "";
        } catch (IOException | RuntimeException e) {
            // A session that was not handed over is dropped, not left holding the whole APK.
            try {
                from.getPackageManager().getPackageInstaller().abandonSession(id);
            } catch (RuntimeException ignored) {
                // Gone already.
            }
            return String.valueOf(e);
        } finally {
            if (session != null) {
                try {
                    session.close();
                } catch (RuntimeException ignored) {
                    // Committed or gone: nothing more to release.
                }
            }
        }
    }

    // At start: drop the sessions of the app's own left from an earlier run that were streamed and
    // never handed over (a hand-off that failed, or the app ended between stage and commit). None can
    // install, but each holds a whole APK. A COMMITTED session is left alone (the batch critic's third
    // look, 2026-11-28): it was handed to Android and may be waiting for the person's confirmation,
    // and abandoning it would close Android's question under them. SessionInfo.isCommitted() came in
    // API 29; before that a committed session cannot be told apart, so none is touched there (a
    // leftover keeps its space on Android 8 to 9, the smaller harm).
    public static void clear(final Context context) {
        synchronized (LOCK) {
            staged = -1;
        }
        if (Build.VERSION.SDK_INT < 29) {
            return;
        }
        PackageInstaller installer = context.getPackageManager().getPackageInstaller();
        for (PackageInstaller.SessionInfo old : installer.getMySessions()) {
            if (old.isCommitted()) {
                continue;
            }
            try {
                installer.abandonSession(old.getSessionId());
            } catch (RuntimeException e) {
                Log.w(TAG, "update: could not drop the earlier session " + old.getSessionId() + ": " + e);
            }
        }
    }

    // Drop the staged session (the person came back before it was handed over).
    public static void abandon(final Activity from) {
        int id;
        synchronized (LOCK) {
            id = staged;
            staged = -1;
        }
        if (id < 0) {
            return;
        }
        try {
            from.getPackageManager().getPackageInstaller().abandonSession(id);
        } catch (RuntimeException e) {
            Log.w(TAG, "update: could not drop the staged session " + id + ": " + e);
        }
    }

    // Stream the checked APK into the session, hashing it on the way: its SHA-256, lowercase hex.
    private static String copy(File apk, PackageInstaller.Session session) throws IOException, NoSuchAlgorithmException {
        MessageDigest digest = MessageDigest.getInstance("SHA-256");
        try (InputStream in = new FileInputStream(apk); OutputStream out = session.openWrite("HumanityOS.apk", 0, apk.length())) {
            byte[] buf = new byte[65536];
            int n;
            while ((n = in.read(buf)) > 0) {
                digest.update(buf, 0, n);
                out.write(buf, 0, n);
            }
            session.fsync(out);
        }
        return hex(digest.digest());
    }

    // Android's answer waiting, taken (null when none waits).
    public static String[] take() {
        synchronized (LOCK) {
            String[] now = outcome;
            outcome = null;
            return now;
        }
    }

    // Whether the network in use is metered (mobile data, or one the person marked so): Android's
    // isActiveNetworkMetered, "true if large transfers should be avoided". Unknown counts as metered.
    public static boolean metered(final Context context) {
        ConnectivityManager cm = (ConnectivityManager) context.getSystemService(Context.CONNECTIVITY_SERVICE);
        return cm == null || cm.isActiveNetworkMetered();
    }

    // Whether the screen is on (PowerManager.isInteractive). Unknown counts as on.
    public static boolean screenOn(final Context context) {
        PowerManager pm = (PowerManager) context.getSystemService(Context.POWER_SERVICE);
        return pm == null || pm.isInteractive();
    }

    // Whether the phone is plugged in to charge, by mains, USB or wireless (2026-11-29, Settings >
    // Updates "Only while charging"): the sticky ACTION_BATTERY_CHANGED broadcast's EXTRA_PLUGGED,
    // read without registering a receiver (a null receiver only returns the sticky intent, and a
    // system broadcast needs no exported flag). Unknown counts as not charging, as an unknown
    // network counts as metered.
    public static boolean charging(final Context context) {
        Intent battery = context.registerReceiver(null, new IntentFilter(Intent.ACTION_BATTERY_CHANGED));
        return battery != null && battery.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0;
    }

    private static void keep(int id, String[] answer) {
        synchronized (LOCK) {
            if (id == current) {
                outcome = answer;
            }
        }
    }

    // A downloaded update's name, as src/updater/phone.rs makes it: HumanityOS-<version>.apk.
    // Anything else (another file, a path with a slash, "..") is refused.
    static boolean safeName(String name) {
        return name != null && name.matches("HumanityOS-[0-9A-Za-z.\\-]+\\.apk") && !name.contains("..");
    }

    // A failure's word, for src/updater/phone.rs to say in plain words. The constants are checked by
    // javac against android.jar.
    static String failureWord(int status) {
        switch (status) {
            case PackageInstaller.STATUS_FAILURE_STORAGE:
                return "storage";
            case PackageInstaller.STATUS_FAILURE_CONFLICT:
                return "conflict";
            case PackageInstaller.STATUS_FAILURE_INCOMPATIBLE:
                return "incompatible";
            case PackageInstaller.STATUS_FAILURE_BLOCKED:
                return "blocked";
            case PackageInstaller.STATUS_FAILURE_INVALID:
                return "invalid";
            default:
                return "other";
        }
    }

    // Android's answer about a session (EXTRA_STATUS), on Android's main thread.
    @Override
    public void onReceive(Context context, Intent intent) {
        int id = intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -1);
        int status = intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
        boolean byItself = intent.getBooleanExtra(BY_ITSELF, false);
        String message = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE);
        Log.i(TAG, "update: session " + id + " answered " + status + (byItself ? " (by itself)" : "") + ": " + message);
        synchronized (LOCK) {
            if (id != current) {
                return;
            }
        }
        if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
            if (byItself) {
                // Android wants the person after all. They are not here (the install by itself
                // starts while they are away), so its window is not popped up over whatever they
                // are doing: the session is dropped and the app asks on its line.
                try {
                    context.getPackageManager().getPackageInstaller().abandonSession(id);
                } catch (RuntimeException e) {
                    Log.w(TAG, "update: could not drop session " + id + ": " + e);
                }
                keep(id, new String[] { "confirm" });
                return;
            }
            // The person tapped Install and is using the app: Android's question, as before.
            Intent confirm = intent.getParcelableExtra(Intent.EXTRA_INTENT);
            if (confirm == null) {
                keep(id, new String[] { "failed", "other", "Android handed back no confirmation" });
                return;
            }
            confirm.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
            try {
                context.startActivity(confirm);
            } catch (RuntimeException e) {
                keep(id, new String[] { "failed", "other", String.valueOf(e) });
            }
            return;
        }
        if (status == PackageInstaller.STATUS_SUCCESS) {
            // Updating itself ends this process, so this is seldom reached; the next start says so.
            return;
        }
        if (status == PackageInstaller.STATUS_FAILURE_ABORTED) {
            // Asked: the person said no in Android's window. By itself: the session this class
            // dropped above ("confirm" already kept), so nothing new.
            if (!byItself) {
                keep(id, new String[] { "declined" });
            }
            return;
        }
        keep(id, new String[] { "failed", failureWord(status), message == null ? "" : message });
    }
}
