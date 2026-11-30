// No graphics adapter could draw the app's pages (2026-11-30, the village pilot's gap C9;
// src/engine/no_gpu.rs, src/renderer/gpu_choice.rs). With no GPU the app cannot draw its own
// words, so Android's own dialog shows them over the app's empty window: what the app needs, what
// this phone offered and why each fell short, and what works instead. One button opens the website
// chat in the phone's browser, the other closes the app. Every word comes from Rust
// (data/i18n/en.json, device.no_gpu_*); this class only shows them. Called through JNI
// (crates/humanity-core/src/platform/android_jni.rs); android_java.rs's test reads this file.
package us.united_humanity.humanityos;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.ActivityNotFoundException;
import android.content.DialogInterface;
import android.content.Intent;
import android.net.Uri;

public final class NoGpu {
    // The dialog on the screen, so showing it again when the app comes back adds no second one.
    private static AlertDialog shown;

    private NoGpu() {}

    // Show the words (title, body, the open button's label, the website chat's address, the close
    // button's label) on the activity's own thread. Not cancellable: Back does not leave an empty
    // window behind; the buttons are the way out.
    public static void show(final Activity activity, final String title, final String body, final String openLabel, final String url, final String closeLabel) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                if (shown != null && shown.isShowing()) {
                    return;
                }
                shown = new AlertDialog.Builder(activity)
                    .setTitle(title)
                    .setMessage(body)
                    .setCancelable(false)
                    .setPositiveButton(openLabel, new DialogInterface.OnClickListener() {
                        @Override
                        public void onClick(DialogInterface dialog, int which) {
                            try {
                                activity.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
                            } catch (ActivityNotFoundException e) {
                                // No browser on the phone: the address is in the words already.
                            }
                        }
                    })
                    .setNegativeButton(closeLabel, new DialogInterface.OnClickListener() {
                        @Override
                        public void onClick(DialogInterface dialog, int which) {
                            activity.finish();
                        }
                    })
                    .show();
            }
        });
    }
}
