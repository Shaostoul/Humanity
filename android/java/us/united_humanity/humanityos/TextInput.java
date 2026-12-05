// The phone's keyboard, typed through a real text connection (2026-12-04, BUG-461; src/gui/text_input.rs
// has the why, the three ways compared and why this one was chosen). The operator, on his OnePlus 9
// Pro: swipe typing and the keyboard's emoji did nothing in the app's text boxes.
//
// The app runs in Android's NativeActivity, whose window hands the app key presses only. A keyboard
// (Gboard, SwiftKey, Samsung's) that finds no text editor in the window falls back to key presses,
// and a swiped word, a picked suggestion, voice typing and every emoji are committed TEXT, which no
// key press carries. So this class gives the keyboard a real editor: an invisible 1x1 view laid over
// NativeActivity's own (addContentView), whose onCreateInputConnection returns Android's own
// BaseInputConnection over an Editable that holds the keyboard's copy of the box being typed in. The
// keyboard then sees a text editor: it offers swipe typing, suggestions, voice typing and emoji, and
// it reads the text before the cursor (capitals at a sentence's start, the space before a swiped
// word, deleting a whole emoji). No library: only Android's own classes (no AppCompat, no
// GameActivity AAR).
//
// The app's thread starts the copy when a box takes the focus (start), puts it right when the box
// changed by itself (sync), shows the keyboard again on a tap (show) and closes it (stop). Each change
// the keyboard makes is reported, after its batch ends, as the copy's whole state (its text, selection
// and composing span, in UTF-16), and the app's thread takes the reports (take) and turns each step
// into egui events; a thread of the app's waits in waitForChange so a typed word draws at once. The
// signatures Rust calls are listed in crates/humanity-core/src/platform/android_java.rs, whose test
// reads this file. Nothing typed is ever written to the log.
package us.united_humanity.humanityos;

import android.app.Activity;
import android.content.Context;
import android.icu.text.BreakIterator;
import android.os.Build;
import android.text.Editable;
import android.text.InputType;
import android.text.Selection;
import android.text.TextUtils;
import android.util.Log;
import android.view.KeyCharacterMap;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.inputmethod.BaseInputConnection;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.ExtractedText;
import android.view.inputmethod.ExtractedTextRequest;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import java.lang.ref.WeakReference;
import java.util.ArrayList;
import java.util.Arrays;

public final class TextInput {
    private static final String TAG = "HumanityOS";

    // The keyboard's copy of the focused box, the number of the copy (each start and sync bumps it,
    // so the app drops a report made on a copy it has since replaced), whether the box is a secret
    // one, and the state reported last. Touched on Android's UI thread only.
    private static Editable copy = Editable.Factory.getInstance().newEditable("");
    private static int generation;
    private static boolean secret;
    private static String[] last;
    // The editor view, weak so a closed activity's window is not kept alive by it.
    private static WeakReference<Field> field = new WeakReference<Field>(null);

    // The reports waiting for the app's thread (seven strings each: kind, generation, text, selection
    // start and end, composing start and end), and whether one came since the app last looked.
    private static final Object LOCK = new Object();
    private static final ArrayList<String> pending = new ArrayList<String>();
    private static boolean signalled;

    private TextInput() {}

    // A text box took the focus: the copy starts as its text and cursor (UTF-16), and the keyboard
    // opens for it, as a password keyboard with no suggestions and no learning for a secret box.
    public static void start(final Activity activity, final String text, final int selStart, final int selEnd, final boolean secretBox, final int gen) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                final Field f = attach(activity);
                secret = secretBox;
                replace(text, selStart, selEnd, gen);
                if (!f.requestFocus()) {
                    Log.w(TAG, "text input: the editor view did not take the focus");
                }
                final InputMethodManager imm = imm(activity);
                // The keyboard reads the new copy and the new box's kind (onCreateInputConnection).
                imm.restartInput(f);
                // Once the focus has reached the input method manager.
                f.post(new Runnable() {
                    @Override
                    public void run() {
                        imm.showSoftInput(f, 0);
                    }
                });
                Log.i(TAG, "text input: the keyboard opened for a " + (secretBox ? "secret box (no suggestions, no learning)" : "text box"));
            }
        });
    }

    // The box changed by itself (a tap moved its cursor, Send emptied it, a mention was put in): the
    // copy becomes its text and cursor, nothing composed. The keyboard reads everything again when the
    // text changed, and only the cursor otherwise.
    public static void sync(final Activity activity, final String text, final int selStart, final int selEnd, final int gen) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                boolean sameText = copy.toString().equals(text);
                replace(text, selStart, selEnd, gen);
                Field f = field.get();
                if (f == null) {
                    return;
                }
                InputMethodManager imm = imm(activity);
                if (sameText) {
                    imm.updateSelection(f, Selection.getSelectionStart(copy), Selection.getSelectionEnd(copy), -1, -1);
                } else {
                    imm.restartInput(f);
                }
            }
        });
    }

    // The box that has the focus was tapped: the keyboard opens again (after Back hid it, BUG-451).
    public static void show(final Activity activity) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                InputMethodManager imm = imm(activity);
                Field f = field.get();
                if (f == null || f.getContext() != activity || f.getParent() == null) {
                    // A new activity (Android made the window again): a new editor in it.
                    f = attach(activity);
                    f.requestFocus();
                    imm.restartInput(f);
                } else if (!f.hasFocus()) {
                    f.requestFocus();
                }
                imm.showSoftInput(f, 0);
            }
        });
    }

    // No box has the focus: the keyboard closes and the editor lets the focus go, so Android does not
    // bring the keyboard back by itself when the app returns to the screen.
    public static void stop(final Activity activity) {
        activity.runOnUiThread(new Runnable() {
            @Override
            public void run() {
                imm(activity).hideSoftInputFromWindow(activity.getWindow().getDecorView().getWindowToken(), 0);
                Field f = field.get();
                if (f != null) {
                    f.clearFocus();
                }
                Log.i(TAG, "text input: the keyboard closed");
            }
        });
    }

    // The reports since the last call, taken (seven strings each, above); null when there are none.
    public static String[] take() {
        synchronized (LOCK) {
            signalled = false;
            if (pending.isEmpty()) {
                return null;
            }
            String[] out = pending.toArray(new String[0]);
            pending.clear();
            return out;
        }
    }

    // Wait (up to 30 seconds) until the keyboard changes the copy: true when it did since the app
    // last looked. The app's "keyboard" thread waits here and asks for a frame on true.
    public static boolean waitForChange() {
        synchronized (LOCK) {
            if (!signalled) {
                try {
                    LOCK.wait(30000);
                } catch (InterruptedException e) {
                    // Nobody interrupts this thread; the app's thread calls again.
                }
            }
            boolean was = signalled;
            signalled = false;
            return was;
        }
    }

    // The editor view in this activity's window, made and laid over NativeActivity's view if it is
    // not there yet.
    private static Field attach(Activity activity) {
        Field f = field.get();
        if (f != null && f.getContext() == activity && f.getParent() != null) {
            return f;
        }
        if (f != null && f.getParent() instanceof ViewGroup) {
            ((ViewGroup) f.getParent()).removeView(f);
        }
        f = new Field(activity);
        // 1x1: Android lets no view without a size take the focus (Android 9 and later).
        activity.addContentView(f, new ViewGroup.LayoutParams(1, 1));
        field = new WeakReference<Field>(f);
        return f;
    }

    private static InputMethodManager imm(Context context) {
        return (InputMethodManager) context.getSystemService(Context.INPUT_METHOD_SERVICE);
    }

    // The copy becomes `text` with this selection (UTF-16), nothing composed, as copy number `gen`;
    // the reports of the copy it replaces are dropped (the app would apply them to a box that has
    // since changed).
    private static void replace(String text, int selStart, int selEnd, int gen) {
        copy = Editable.Factory.getInstance().newEditable(text);
        int n = copy.length();
        Selection.setSelection(copy, Math.max(0, Math.min(selStart, n)), Math.max(0, Math.min(selEnd, n)));
        generation = gen;
        synchronized (LOCK) {
            pending.clear();
        }
        last = state();
    }

    // The copy's selection and composing span (UTF-16; the composing span -1, -1 when nothing is being
    // composed): selection start, selection end, composing start, composing end.
    private static int[] marks() {
        int ss = Selection.getSelectionStart(copy);
        int se = Selection.getSelectionEnd(copy);
        if (ss < 0 || se < 0) {
            ss = copy.length();
            se = ss;
        }
        return new int[] { ss, se, BaseInputConnection.getComposingSpanStart(copy), BaseInputConnection.getComposingSpanEnd(copy) };
    }

    private static String[] state() {
        int[] m = marks();
        return new String[] { "state", Integer.toString(generation), copy.toString(), Integer.toString(m[0]), Integer.toString(m[1]), Integer.toString(m[2]), Integer.toString(m[3]) };
    }

    // After a change (the keyboard's outermost batch ended): the copy's state for the app, unless it
    // is what was reported last, and the keyboard told where the cursor and the composed word are now
    // (every keyboard checks its own idea of them against this).
    static void report(View view) {
        String[] now = state();
        if (Arrays.equals(now, last)) {
            return;
        }
        last = now;
        queue(now);
        int[] m = marks();
        imm(view.getContext()).updateSelection(view, m[0], m[1], m[2], m[3]);
    }

    // A key the copy cannot show (Backspace with nothing before the cursor in the copy, an arrow up
    // or down, Escape), for the box itself: the app presses it in egui.
    static void key(String name) {
        queue(new String[] { "key", Integer.toString(generation), name, "0", "0", "-1", "-1" });
    }

    private static void queue(String[] item) {
        synchronized (LOCK) {
            pending.addAll(Arrays.asList(item));
            signalled = true;
            LOCK.notifyAll();
        }
    }

    // The start of the grapheme before `at` (an emoji with its skin tone, a flag, a family joined by
    // zero-width joiners: one), by Android's ICU.
    static int graphemeBefore(CharSequence text, int at) {
        BreakIterator it = BreakIterator.getCharacterInstance();
        it.setText(text.toString());
        int p = it.preceding(at);
        return p == BreakIterator.DONE ? Math.max(0, at - 1) : p;
    }

    // The end of the grapheme after `at`.
    static int graphemeAfter(CharSequence text, int at) {
        BreakIterator it = BreakIterator.getCharacterInstance();
        it.setText(text.toString());
        int p = it.following(at);
        return p == BreakIterator.DONE ? Math.min(text.length(), at + 1) : p;
    }

    // The editor the keyboard sees: draws nothing (the app draws the box), takes the focus while a
    // box is being typed in.
    static final class Field extends View {
        Field(Context context) {
            super(context);
            setFocusable(true);
            setFocusableInTouchMode(true);
        }

        @Override
        public boolean onCheckIsTextEditor() {
            return true;
        }

        // What kind of box it is and what it holds, for the keyboard. Enter is the box's to decide (a
        // new line, or Send), so the keyboard shows its own Enter key and no action key; never the
        // full-screen editing view some keyboards open when turned sideways.
        @Override
        public InputConnection onCreateInputConnection(EditorInfo out) {
            int type = InputType.TYPE_CLASS_TEXT;
            int options = EditorInfo.IME_ACTION_NONE | EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_ENTER_ACTION;
            if (secret) {
                // A passphrase, a PIN, the recovery phrase: no suggestions, and nothing learned into
                // the keyboard's dictionary.
                type |= InputType.TYPE_TEXT_VARIATION_PASSWORD | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
                options |= EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING;
            } else {
                type |= InputType.TYPE_TEXT_FLAG_CAP_SENTENCES | InputType.TYPE_TEXT_FLAG_AUTO_CORRECT | InputType.TYPE_TEXT_FLAG_MULTI_LINE;
            }
            out.inputType = type;
            out.imeOptions = options;
            int[] m = marks();
            out.initialSelStart = m[0];
            out.initialSelEnd = m[1];
            out.initialCapsMode = TextUtils.getCapsMode(copy, Math.min(m[0], m[1]), type);
            if (!secret && Build.VERSION.SDK_INT >= 30) {
                out.setInitialSurroundingText(copy);
            }
            return new Connection(this);
        }
    }

    // Android's own full editor over the copy (BaseInputConnection does the commits, the composing,
    // the deleting and reading the text around the cursor), with a report after each change and the
    // keys handled here.
    static final class Connection extends BaseInputConnection {
        private final View view;
        private int batch;

        Connection(View view) {
            super(view, true);
            this.view = view;
        }

        @Override
        public Editable getEditable() {
            return copy;
        }

        // BaseInputConnection opens a batch around each of its own edits, and a keyboard around
        // several (a swipe: the last word finished, a space, the next word composing): the copy is
        // reported once, when the outermost batch ends, so the app sees each step whole.
        @Override
        public boolean beginBatchEdit() {
            batch++;
            return true;
        }

        @Override
        public boolean endBatchEdit() {
            if (batch > 0) {
                batch--;
            }
            if (batch == 0) {
                report(view);
            }
            return batch > 0;
        }

        // BaseInputConnection moves the selection outside a batch: inside one here, so it is reported.
        @Override
        public boolean setSelection(int start, int end) {
            beginBatchEdit();
            boolean done = super.setSelection(start, end);
            endBatchEdit();
            return done;
        }

        // A keyboard's Backspace with nothing before the cursor in the copy (a page put text in the box
        // the copy does not hold) still reaches the box, as the key.
        @Override
        public boolean deleteSurroundingText(int before, int after) {
            nothingBefore(before);
            return super.deleteSurroundingText(before, after);
        }

        @Override
        public boolean deleteSurroundingTextInCodePoints(int before, int after) {
            nothingBefore(before);
            return super.deleteSurroundingTextInCodePoints(before, after);
        }

        private void nothingBefore(int before) {
            int[] m = marks();
            if (before > 0 && m[0] == 0 && m[1] == 0 && m[2] == m[3]) {
                key("Backspace");
            }
        }

        // What some keyboards read instead of the text around the cursor: the whole copy.
        @Override
        public ExtractedText getExtractedText(ExtractedTextRequest request, int flags) {
            int[] m = marks();
            ExtractedText out = new ExtractedText();
            out.text = copy.toString();
            out.startOffset = 0;
            out.partialStartOffset = -1;
            out.partialEndOffset = -1;
            out.selectionStart = m[0];
            out.selectionEnd = m[1];
            return out;
        }

        // A key the keyboard presses (Backspace, Enter, an arrow, a letter on keyboards that type
        // letters as keys). Handled here and never handed to BaseInputConnection's own: that sends the
        // key through the window, whose input NativeActivity takes, so the box would get the key while
        // the copy stayed as it was.
        @Override
        public boolean sendKeyEvent(KeyEvent event) {
            int action = event.getAction();
            if (action == KeyEvent.ACTION_MULTIPLE) {
                if (event.getKeyCode() == KeyEvent.KEYCODE_UNKNOWN) {
                    // Several characters in one event (an emoji, on some keyboards).
                    String chars = event.getCharacters();
                    if (chars != null && chars.length() > 0) {
                        commitText(chars, 1);
                    }
                } else {
                    for (int i = 0; i < event.getRepeatCount(); i++) {
                        keyDown(event);
                    }
                }
            } else if (action == KeyEvent.ACTION_DOWN) {
                keyDown(event);
            }
            return true;
        }

        private void keyDown(KeyEvent event) {
            switch (event.getKeyCode()) {
                case KeyEvent.KEYCODE_DEL:
                    deleteBack();
                    return;
                case KeyEvent.KEYCODE_FORWARD_DEL:
                    deleteForward();
                    return;
                case KeyEvent.KEYCODE_ENTER:
                case KeyEvent.KEYCODE_NUMPAD_ENTER:
                    // The word being composed is finished, then the newline (the box's Enter).
                    beginBatchEdit();
                    finishComposingText();
                    commitText("\n", 1);
                    endBatchEdit();
                    return;
                case KeyEvent.KEYCODE_DPAD_LEFT:
                    move(-1);
                    return;
                case KeyEvent.KEYCODE_DPAD_RIGHT:
                    move(1);
                    return;
                case KeyEvent.KEYCODE_DPAD_UP:
                    key("ArrowUp");
                    return;
                case KeyEvent.KEYCODE_DPAD_DOWN:
                    key("ArrowDown");
                    return;
                case KeyEvent.KEYCODE_MOVE_HOME:
                    key("Home");
                    return;
                case KeyEvent.KEYCODE_MOVE_END:
                    key("End");
                    return;
                case KeyEvent.KEYCODE_TAB:
                    key("Tab");
                    return;
                case KeyEvent.KEYCODE_ESCAPE:
                    key("Escape");
                    return;
                default:
                    int c = event.getUnicodeChar();
                    if (c > 0 && (c & KeyCharacterMap.COMBINING_ACCENT) == 0) {
                        commitText(new String(Character.toChars(c)), 1);
                    }
            }
        }

        // Backspace: the selection, else the whole grapheme before the cursor, else (nothing before
        // the cursor in the copy) the key, for the box.
        private void deleteBack() {
            beginBatchEdit();
            finishComposingText();
            int[] m = marks();
            int a = Math.min(m[0], m[1]);
            int b = Math.max(m[0], m[1]);
            if (a != b) {
                copy.delete(a, b);
            } else if (a > 0) {
                copy.delete(graphemeBefore(copy, a), a);
            } else {
                key("Backspace");
            }
            endBatchEdit();
        }

        // Forward delete: the selection, else the whole grapheme after the cursor, else the key.
        private void deleteForward() {
            beginBatchEdit();
            finishComposingText();
            int[] m = marks();
            int a = Math.min(m[0], m[1]);
            int b = Math.max(m[0], m[1]);
            if (a != b) {
                copy.delete(a, b);
            } else if (b < copy.length()) {
                copy.delete(b, graphemeAfter(copy, b));
            } else {
                key("Delete");
            }
            endBatchEdit();
        }

        // An arrow left (-1) or right (1): to that side of a selection, else one grapheme, else (the
        // copy's edge) the key, for the box.
        private void move(int dir) {
            int[] m = marks();
            int a = Math.min(m[0], m[1]);
            int b = Math.max(m[0], m[1]);
            int to;
            if (a != b) {
                to = dir < 0 ? a : b;
            } else if (dir < 0 && a > 0) {
                to = graphemeBefore(copy, a);
            } else if (dir > 0 && a < copy.length()) {
                to = graphemeAfter(copy, a);
            } else {
                key(dir < 0 ? "ArrowLeft" : "ArrowRight");
                return;
            }
            beginBatchEdit();
            finishComposingText();
            Selection.setSelection(copy, to);
            endBatchEdit();
        }
    }
}
