// What brings the app forward from outside it (2026-11-30; docs/design/notifications.md section 13,
// src/links/mod.rs): a tap on one of the app's message notices, and a humanityos:// link (a server's
// join link, a person's link later) tapped on a web page.
//
// WHY AN ACTIVITY OF ITS OWN. The app is Android's own NativeActivity, launched singleTask, so a
// second intent sent to it while it runs goes to onNewIntent, which NativeActivity ignores and the
// app cannot override (android-activity 0.6.1 sets only the NDK's callbacks: PickFiles.java lists
// them). getIntent() keeps answering with the intent that first started it. So every arrival is
// sent to this small activity instead: it keeps what arrived for the app's thread to take (take),
// brings the app to the front through the launcher's own intent, and finishes, all inside onCreate
// (Theme.NoDisplay asks for exactly that: no window, finished before onResume). It works whether
// the app was running, in the background, or not started at all: in the last case Android starts
// the process for this activity, which then starts the app in the same process, where take() finds
// what it kept.
//
// TWO DOORS, ONE CLASS. The manifest declares this activity NOT exported (only the app's own
// notices, through their PendingIntent, reach it by its own name) and an alias of it, OpenLink,
// exported with the humanityos:// intent filter (any app or web page may send a link). Which door an
// intent came through is its component's class name, which Android sets and a sender cannot forge,
// so a notice's extras are read only when it came through the private door: another app can send
// a link, never pretend to be a notice. Even a notice's extras only open a conversation on a server
// the person already saved (gui/notice_panel.rs open_entry), and a link only ever ASKS
// (src/links/join.rs): nothing here connects anywhere.
//
// The signatures Rust uses are listed in crates/humanity-core/src/platform/android_java.rs, whose
// tests read this file.
package us.united_humanity.humanityos;

import android.app.Activity;
import android.content.Intent;
import android.net.Uri;
import android.os.Bundle;
import java.util.ArrayList;

public final class Arrive extends Activity {
    // The extras a notice's tap carries (Notices.show): the server, the conversation as the Chat
    // page names it ("dm:<key>", a room's id, "task:<n>") and the room, empty for a person.
    static final String EXTRA_SERVER = "us.united_humanity.humanityos.server";
    static final String EXTRA_CONVERSATION = "us.united_humanity.humanityos.conversation";
    static final String EXTRA_ROOM = "us.united_humanity.humanityos.room";
    // The exported alias the manifest declares with the humanityos:// filter.
    static final String LINK_DOOR = "us.united_humanity.humanityos.OpenLink";
    // A link longer than this is not one of ours (src/links/mod.rs MAX_LINK).
    private static final int MAX_LINK = 2048;
    // At most this many arrivals wait for the app; the oldest go first.
    private static final int KEPT = 8;

    private static final Object LOCK = new Object();
    private static final ArrayList<String[]> waiting = new ArrayList<String[]>();

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        String[] arrival = arrivalOf(getIntent());
        if (arrival != null) {
            synchronized (LOCK) {
                if (waiting.size() >= KEPT) {
                    waiting.remove(0);
                }
                waiting.add(arrival);
            }
        }
        Intent open = getPackageManager().getLaunchIntentForPackage(getPackageName());
        if (open != null) {
            open.setFlags(Intent.FLAG_ACTIVITY_NEW_TASK | Intent.FLAG_ACTIVITY_RESET_TASK_IF_NEEDED);
            try {
                startActivity(open);
            } catch (RuntimeException e) {
                android.util.Log.w("HumanityOS", "could not bring the app forward: " + e);
            }
        }
        finish();
    }

    // What arrived: {"link", the link} through the link door, {"notice", server, conversation,
    // room} through the private door, null for neither.
    static String[] arrivalOf(Intent intent) {
        if (intent == null) {
            return null;
        }
        boolean throughLink = intent.getComponent() != null && LINK_DOOR.equals(intent.getComponent().getClassName());
        if (throughLink) {
            Uri data = intent.getData();
            if (data == null) {
                return null;
            }
            String link = data.toString();
            if (link.length() > MAX_LINK) {
                return null;
            }
            return new String[] {"link", link};
        }
        String server = intent.getStringExtra(EXTRA_SERVER);
        String conversation = intent.getStringExtra(EXTRA_CONVERSATION);
        if (server == null || conversation == null || server.isEmpty() || conversation.isEmpty()) {
            return null;
        }
        String room = intent.getStringExtra(EXTRA_ROOM);
        return new String[] {"notice", server, conversation, room == null ? "" : room};
    }

    // The oldest arrival not yet taken, or null when none waits. Called on the app's thread.
    public static String[] take() {
        synchronized (LOCK) {
            if (waiting.isEmpty()) {
                return null;
            }
            return waiting.remove(0);
        }
    }
}
