// The microphone, for calls and voice rooms (2026-11-30, the village pilot's gap C3;
// src/gui/pages/chat/call_gate.rs). Asked for only at the moment a person starts or answers a call
// or joins a voice room, after the app's own card has said why in words: never at install, never
// at start. Android's answer is not delivered to a NativeActivity (it has no
// onRequestPermissionsResult of its own), so the Rust side looks: allowed() once Android's question
// has closed, and canAskAgain() to tell "not now" from "Don't allow" for good. The signatures Rust
// calls are listed in crates/humanity-core/src/platform/android_java.rs, whose test reads this file;
// tests/android_manifest_lint.rs holds the manifest's RECORD_AUDIO.
package us.united_humanity.humanityos;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.net.Uri;
import android.provider.Settings;

public final class Microphone {
    private static final String PERMISSION = "android.permission.RECORD_AUDIO";
    private static final int REQUEST = 2;

    private Microphone() {}

    // Whether the person lets the app use the microphone (on Android 11 and later "Only this time"
    // counts until Android takes it back).
    public static boolean allowed(Context ctx) {
        return ctx.checkSelfPermission(PERMISSION) == PackageManager.PERMISSION_GRANTED;
    }

    // Ask the person, with Android's own question on the app's screen. Android may answer without
    // asking when the person chose "Don't allow" before (twice, on Android 11 and later).
    public static void ask(final Activity activity) {
        if (allowed(activity)) {
            return;
        }
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                activity.requestPermissions(new String[] {PERMISSION}, REQUEST);
            }
        });
    }

    // Whether asking again shows Android's question: true after a refusal Android will still ask
    // about; false before the first ask, and once Android stopped asking (then only Android's
    // settings can allow it).
    public static boolean canAskAgain(Activity activity) {
        return activity.shouldShowRequestPermissionRationale(PERMISSION);
    }

    // Open Android's settings page for this app, where Permissions, Microphone can be allowed.
    public static void openSettings(final Activity activity) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                Intent open = new Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", activity.getPackageName(), null));
                open.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
                activity.startActivity(open);
            }
        });
    }
}
