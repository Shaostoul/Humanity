// Staying connected comes back by itself after the phone restarts, or after the app updates
// (2026-12-04, BUG-462; docs/design/notifications.md, android/README.md "Staying connected").
//
// WHY. The chat connection is the Rust side's own, and Rust ran only once NativeActivity had loaded
// the library, so after a restart nothing reconnected until the person opened the app, even with
// Stay connected on (BUG-447, item 5). A service started here alone would hold a "staying
// connected" notification over a process with no connection. So this receiver loads the library
// itself and hands over to Rust (src/android.rs `Java_us_united_1humanity_humanityos_Boot_reconnect`,
// src/engine/connection_only.rs), which reads the person's settings, starts ChatService with its
// words and runs the connection and the notices with no window. When the person opens the app,
// the windowed app takes over in the same process.
//
// ONLY WHEN STAY CONNECTED IS ON. The manifest declares this receiver disabled
// (android:enabled="false"), so on a phone where the person never turned Stay connected on
// nothing of the app runs at a restart at all; the app turns it on and off to match the switch
// (follow, called by the Rust side at every start and whenever the switch changes). Android keeps
// that choice across restarts and updates, as its own documentation says ("Start an alarm when
// the device restarts", developer.android.com/develop/background-work/services/alarms/schedule,
// read 2026-12-04). Rust reads the switch again before it starts anything.
//
// WHAT ANDROID ALLOWS (read 2026-12-04). Apps targeting Android 12 or later may not start a
// foreground service from the background, with exemptions; one is when the app, after a reboot,
// "receives the ACTION_BOOT_COMPLETED, ACTION_LOCKED_BOOT_COMPLETED, or ACTION_MY_PACKAGE_REPLACED
// intent action in a broadcast receiver"
// (developer.android.com/develop/background-work/services/fgs/restrictions-bg-start). Android 15
// forbids a BOOT_COMPLETED receiver to start a foreground service of the types dataSync, camera,
// mediaPlayback, phoneCall, mediaProjection and microphone (microphone since Android 14)
// (developer.android.com/about/versions/15/behavior-changes-15, "Restrictions on BOOT_COMPLETED
// broadcast receivers launching foreground services"). ChatService is specialUse, which neither
// list names, so it may start here on every Android version the app runs on (8 and later; it
// targets 15). Rust starts it first within this call, before onReceive returns, while the
// exemption certainly holds; then lays out an update's files (quick renames, the same step the
// windowed start takes), and the slow part (the app's state, the connection) runs on a thread of
// its own afterwards.
//
// BOOT_COMPLETED arrives after the person first unlocks the phone (the app's folder is readable
// only then); LOCKED_BOOT_COMPLETED would come earlier, when nothing of the app's could be read.
// MY_PACKAGE_REPLACED arrives after an update replaced the app. Not exported: only Android sends
// these two broadcasts, and nothing else on the phone may reach this receiver.
package us.united_humanity.humanityos;

import android.content.BroadcastReceiver;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.util.Log;

public final class Boot extends BroadcastReceiver {
    // The Rust side's start without a window (src/android.rs): the Application and the app's own
    // folder (getFilesDir, the folder NativeActivity hands the windowed app).
    private static native void reconnect(Context app, String filesDir);

    @Override
    public void onReceive(Context ctx, Intent intent) {
        String action = intent == null ? null : intent.getAction();
        if (!Intent.ACTION_BOOT_COMPLETED.equals(action) && !Intent.ACTION_MY_PACKAGE_REPLACED.equals(action)) {
            return;
        }
        Context app = ctx.getApplicationContext();
        try {
            System.loadLibrary("humanity_engine");
            reconnect(app, app.getFilesDir().getAbsolutePath());
        } catch (Throwable failed) {
            // UnsatisfiedLinkError (no library), or a RuntimeException the Rust side threw: the app
            // starts as before when the person opens it.
            Log.w("HumanityOS", "staying connected did not start by itself after " + action + ": " + failed);
        }
    }

    // Turn this receiver on or off to match Stay connected. DONT_KILL_APP: without it Android would
    // end the running app to apply the change.
    public static void follow(Context ctx, boolean on) {
        ctx.getPackageManager().setComponentEnabledSetting(
            new ComponentName(ctx, Boot.class),
            on ? PackageManager.COMPONENT_ENABLED_STATE_ENABLED : PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
            PackageManager.DONT_KILL_APP);
    }
}
