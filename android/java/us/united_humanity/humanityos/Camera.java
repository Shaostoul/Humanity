// The camera, for scanning a code (2026-12-08, the village pilot's gaps C6 (b) and C11 (c);
// src/gui/scan/). Asked for only when the person taps Scan, after the app's own card has said why in
// words: never at install, never at start (the manifest's CAMERA asks nothing then). Android's answer
// is not delivered to a NativeActivity, so the Rust side looks, as it does for the microphone
// (Microphone.java): allowed() once Android's question has closed, canAskAgain() to tell "not now"
// from "Don't allow" for good.
//
// The capture is Camera2, Android's own camera interface since Android 5.0 (API 21), so the APK
// carries no library for it (CameraX would need Gradle, a LifecycleOwner NativeActivity is not, and
// about 2.6 MB of AARs before shrinking: docs/reference/research/2026-12-08-qr-scanning/). The back
// camera streams YUV_420_888 frames into an ImageReader at most 1280 pixels wide; a QR code needs
// only brightness, so only the Y plane (the brightness, one byte a pixel) is kept, and only when the
// Rust side has asked for the next frame (take), so a frame is copied about as often as the app reads
// codes, not 30 times a second. Nothing is saved or sent: the newest frame lives in memory until
// the next one replaces it, and stop() forgets it.
//
// Video calls are NOT this class's job (docs/design/platforms.md, "Scanning a code"): they would need the
// colour planes too, the front camera, a steady frame rate and an encoder.
//
// The signatures Rust calls are listed in crates/humanity-core/src/platform/android_java.rs, whose
// test reads this file; tests/android_manifest_lint.rs holds the manifest's CAMERA.
package us.united_humanity.humanityos;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.ImageFormat;
import android.hardware.camera2.CameraAccessException;
import android.hardware.camera2.CameraCaptureSession;
import android.hardware.camera2.CameraCharacteristics;
import android.hardware.camera2.CameraDevice;
import android.hardware.camera2.CameraManager;
import android.hardware.camera2.CaptureRequest;
import android.hardware.camera2.params.StreamConfigurationMap;
import android.media.Image;
import android.media.ImageReader;
import android.net.Uri;
import android.os.Handler;
import android.os.HandlerThread;
import android.provider.Settings;
import android.util.Size;
import android.view.Surface;
import java.nio.ByteBuffer;
import java.util.Collections;

public final class Camera {
    private static final String PERMISSION = "android.permission.CAMERA";
    private static final int REQUEST = 3;
    // The widest frame asked for: enough for a device-link code (65 modules across) held at a
    // comfortable distance, and about 15 ms to read on a desktop core (the research's measure).
    private static final int MOST = 1280;

    private static final Object LOCK = new Object();
    // Everything below is guarded by LOCK.
    private static HandlerThread thread;
    private static Handler handler;
    private static CameraDevice device;
    private static CameraCaptureSession session;
    private static ImageReader reader;
    private static CaptureRequest.Builder request;
    // "off", "opening", "on", or "failed:" and why (permission, no_camera, in_use, disabled,
    // disconnected, error): src/gui/scan/camera.rs reads it.
    private static String state = "off";
    private static int sensorDegrees = 90;
    private static int focusMode = -1;
    private static boolean hasLight;
    private static boolean light;
    private static int width;
    private static int height;
    private static byte[] frame;
    private static boolean fresh;
    private static boolean wanted;
    // Which start the callbacks belong to: a callback from a camera already stopped is ignored.
    private static int generation;

    private Camera() {}

    // Whether the person lets the app use the camera (on Android 11 and later "Only this time"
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

    // Open Android's settings page for this app, where Permissions, Camera can be allowed.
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

    // Open the back camera and start its frames: "" when it is on its way (state() says when it is
    // on), else why not (permission, no_camera, in_use, disabled, error). Starting a camera already
    // on or opening changes nothing.
    public static String start(Activity activity) {
        synchronized (LOCK) {
            if (device != null || "opening".equals(state)) {
                return "";
            }
            if (!allowed(activity)) {
                return fail("permission");
            }
            CameraManager manager = (CameraManager) activity.getSystemService(Context.CAMERA_SERVICE);
            if (manager == null) {
                return fail("no_camera");
            }
            String id;
            CameraCharacteristics chars;
            try {
                id = backCamera(manager);
                if (id == null) {
                    return fail("no_camera");
                }
                chars = manager.getCameraCharacteristics(id);
            } catch (CameraAccessException e) {
                return fail(reasonOf(e));
            } catch (RuntimeException e) {
                return fail("error");
            }
            StreamConfigurationMap map = chars.get(CameraCharacteristics.SCALER_STREAM_CONFIGURATION_MAP);
            Size size = map == null ? null : choose(map.getOutputSizes(ImageFormat.YUV_420_888));
            if (size == null) {
                return fail("error");
            }
            Integer orientation = chars.get(CameraCharacteristics.SENSOR_ORIENTATION);
            sensorDegrees = orientation == null ? 90 : orientation;
            Boolean flash = chars.get(CameraCharacteristics.FLASH_INFO_AVAILABLE);
            hasLight = flash != null && flash;
            light = false;
            focusMode = chooseFocus(chars.get(CameraCharacteristics.CONTROL_AF_AVAILABLE_MODES));
            width = size.getWidth();
            height = size.getHeight();
            frame = new byte[width * height];
            fresh = false;
            wanted = true;
            final int gen = ++generation;
            thread = new HandlerThread("HumanityOS camera");
            thread.start();
            handler = new Handler(thread.getLooper());
            reader = ImageReader.newInstance(width, height, ImageFormat.YUV_420_888, 2);
            reader.setOnImageAvailableListener(new ImageReader.OnImageAvailableListener() {
                @Override
                public void onImageAvailable(ImageReader r) {
                    keep(r, gen);
                }
            }, handler);
            state = "opening";
            try {
                manager.openCamera(id, new CameraDevice.StateCallback() {
                    @Override
                    public void onOpened(CameraDevice d) {
                        opened(d, gen);
                    }

                    @Override
                    public void onDisconnected(CameraDevice d) {
                        d.close();
                        ended(gen, "disconnected");
                    }

                    @Override
                    public void onError(CameraDevice d, int error) {
                        d.close();
                        ended(gen, errorOf(error));
                    }
                }, handler);
            } catch (CameraAccessException e) {
                return fail(reasonOf(e));
            } catch (SecurityException e) {
                return fail("permission");
            } catch (RuntimeException e) {
                return fail("error");
            }
            return "";
        }
    }

    // Stop the camera and forget its last frame. Safe to call at any time, as often as wanted.
    public static void stop() {
        synchronized (LOCK) {
            stopLocked();
            state = "off";
        }
    }

    // "off", "opening", "on", or "failed:" and why.
    public static String state() {
        synchronized (LOCK) {
            return state;
        }
    }

    // The newest frame not taken yet, or null: 12 bytes of header (width, height, and the degrees
    // to turn it clockwise to stand upright on the screen as the phone is held now, each a
    // big-endian int), then width * height bytes of brightness, row by row. Asks for the next.
    public static byte[] take(Activity activity) {
        synchronized (LOCK) {
            wanted = true;
            if (!fresh || frame == null) {
                return null;
            }
            fresh = false;
            int n = width * height;
            byte[] out = new byte[12 + n];
            putInt(out, 0, width);
            putInt(out, 4, height);
            putInt(out, 8, upright(activity));
            System.arraycopy(frame, 0, out, 12, n);
            return out;
        }
    }

    // Whether the camera has a light (a flash that can stay on). Known once the camera started.
    public static boolean hasLight() {
        synchronized (LOCK) {
            return hasLight;
        }
    }

    // Turn the light on or off while the camera is on: false when it cannot.
    public static boolean light(boolean on) {
        synchronized (LOCK) {
            if (!hasLight || session == null || request == null) {
                return false;
            }
            light = on;
            return repeat();
        }
    }

    // ── Inside ────────────────────────────────────────────────────────────────

    private static String fail(String why) {
        stopLocked();
        state = "failed:" + why;
        return why;
    }

    private static void stopLocked() {
        generation++;
        if (session != null) {
            try {
                session.close();
            } catch (RuntimeException e) {
                // already closed
            }
            session = null;
        }
        if (device != null) {
            try {
                device.close();
            } catch (RuntimeException e) {
                // already closed
            }
            device = null;
        }
        if (reader != null) {
            reader.close();
            reader = null;
        }
        if (thread != null) {
            thread.quitSafely();
            thread = null;
            handler = null;
        }
        request = null;
        frame = null;
        fresh = false;
        light = false;
    }

    private static void ended(int gen, String why) {
        synchronized (LOCK) {
            if (gen != generation) {
                return;
            }
            stopLocked();
            state = "failed:" + why;
        }
    }

    @SuppressWarnings("deprecation")
    private static void opened(CameraDevice d, final int gen) {
        synchronized (LOCK) {
            if (gen != generation || reader == null) {
                d.close();
                return;
            }
            device = d;
            try {
                // The List<Surface> form (API 21; deprecated at 30 but kept by Android): one target,
                // the reader.
                d.createCaptureSession(Collections.singletonList(reader.getSurface()), new CameraCaptureSession.StateCallback() {
                    @Override
                    public void onConfigured(CameraCaptureSession s) {
                        configured(s, gen);
                    }

                    @Override
                    public void onConfigureFailed(CameraCaptureSession s) {
                        s.close();
                        ended(gen, "error");
                    }
                }, handler);
            } catch (CameraAccessException e) {
                stopLocked();
                state = "failed:" + reasonOf(e);
            } catch (RuntimeException e) {
                stopLocked();
                state = "failed:error";
            }
        }
    }

    private static void configured(CameraCaptureSession s, int gen) {
        synchronized (LOCK) {
            if (gen != generation || device == null || reader == null) {
                s.close();
                return;
            }
            session = s;
            try {
                request = device.createCaptureRequest(CameraDevice.TEMPLATE_PREVIEW);
            } catch (CameraAccessException e) {
                stopLocked();
                state = "failed:" + reasonOf(e);
                return;
            } catch (RuntimeException e) {
                stopLocked();
                state = "failed:error";
                return;
            }
            request.addTarget(reader.getSurface());
            request.set(CaptureRequest.CONTROL_MODE, CaptureRequest.CONTROL_MODE_AUTO);
            if (focusMode >= 0) {
                request.set(CaptureRequest.CONTROL_AF_MODE, focusMode);
            }
            if (repeat()) {
                state = "on";
            }
        }
    }

    // (Re)start the stream with the light as asked. Holding LOCK.
    private static boolean repeat() {
        request.set(CaptureRequest.FLASH_MODE, light ? CaptureRequest.FLASH_MODE_TORCH : CaptureRequest.FLASH_MODE_OFF);
        try {
            session.setRepeatingRequest(request.build(), null, handler);
            return true;
        } catch (CameraAccessException e) {
            stopLocked();
            state = "failed:" + reasonOf(e);
        } catch (RuntimeException e) {
            stopLocked();
            state = "failed:error";
        }
        return false;
    }

    // A frame arrived (the camera thread): keep its brightness when the Rust side asked for one.
    private static void keep(ImageReader r, int gen) {
        Image image = null;
        try {
            image = r.acquireLatestImage();
            if (image == null) {
                return;
            }
            synchronized (LOCK) {
                if (gen != generation || !wanted || frame == null) {
                    return;
                }
                Image.Plane y = image.getPlanes()[0];
                ByteBuffer buf = y.getBuffer();
                int rowStride = y.getRowStride();
                int pixelStride = y.getPixelStride();
                int w = Math.min(width, image.getWidth());
                int h = Math.min(height, image.getHeight());
                for (int row = 0; row < h; row++) {
                    if (pixelStride == 1) {
                        buf.position(row * rowStride);
                        buf.get(frame, row * width, w);
                    } else {
                        for (int x = 0; x < w; x++) {
                            frame[row * width + x] = buf.get(row * rowStride + x * pixelStride);
                        }
                    }
                }
                fresh = true;
                wanted = false;
            }
        } catch (RuntimeException e) {
            // The reader closed under this frame (the camera stopped): nothing to keep.
        } finally {
            if (image != null) {
                try {
                    image.close();
                } catch (RuntimeException e) {
                    // its reader closed first: nothing left to give back
                }
            }
        }
    }

    private static String backCamera(CameraManager manager) throws CameraAccessException {
        String first = null;
        for (String id : manager.getCameraIdList()) {
            if (first == null) {
                first = id;
            }
            Integer facing = manager.getCameraCharacteristics(id).get(CameraCharacteristics.LENS_FACING);
            if (facing != null && facing == CameraCharacteristics.LENS_FACING_BACK) {
                return id;
            }
        }
        return first;
    }

    // The largest size no wider or taller than MOST; else the smallest.
    private static Size choose(Size[] sizes) {
        if (sizes == null || sizes.length == 0) {
            return null;
        }
        Size best = null;
        Size smallest = sizes[0];
        for (Size s : sizes) {
            long area = (long) s.getWidth() * s.getHeight();
            if ((long) smallest.getWidth() * smallest.getHeight() > area) {
                smallest = s;
            }
            if (Math.max(s.getWidth(), s.getHeight()) <= MOST && (best == null || (long) best.getWidth() * best.getHeight() < area)) {
                best = s;
            }
        }
        return best != null ? best : smallest;
    }

    // Continuous focus, which keeps a code held close sharp without a tap: for pictures, else for
    // video; -1 when the camera has neither (a fixed-focus camera).
    private static int chooseFocus(int[] modes) {
        if (modes == null) {
            return -1;
        }
        int found = -1;
        for (int m : modes) {
            if (m == CameraCharacteristics.CONTROL_AF_MODE_CONTINUOUS_PICTURE) {
                return m;
            }
            if (m == CameraCharacteristics.CONTROL_AF_MODE_CONTINUOUS_VIDEO) {
                found = m;
            }
        }
        return found;
    }

    // The degrees to turn a back-camera frame clockwise to stand upright as the phone is held now.
    @SuppressWarnings("deprecation")
    private static int upright(Activity activity) {
        int display = 0;
        try {
            switch (activity.getWindowManager().getDefaultDisplay().getRotation()) {
                case Surface.ROTATION_90:
                    display = 90;
                    break;
                case Surface.ROTATION_180:
                    display = 180;
                    break;
                case Surface.ROTATION_270:
                    display = 270;
                    break;
                default:
                    display = 0;
            }
        } catch (RuntimeException e) {
            display = 0;
        }
        return (sensorDegrees - display + 360) % 360;
    }

    private static String reasonOf(CameraAccessException e) {
        switch (e.getReason()) {
            case CameraAccessException.CAMERA_DISABLED:
                return "disabled";
            case CameraAccessException.CAMERA_IN_USE:
            case CameraAccessException.MAX_CAMERAS_IN_USE:
                return "in_use";
            case CameraAccessException.CAMERA_DISCONNECTED:
                return "disconnected";
            default:
                return "error";
        }
    }

    private static String errorOf(int error) {
        switch (error) {
            case CameraDevice.StateCallback.ERROR_CAMERA_IN_USE:
            case CameraDevice.StateCallback.ERROR_MAX_CAMERAS_IN_USE:
                return "in_use";
            case CameraDevice.StateCallback.ERROR_CAMERA_DISABLED:
                return "disabled";
            default:
                return "error";
        }
    }

    private static void putInt(byte[] out, int at, int v) {
        out[at] = (byte) (v >>> 24);
        out[at + 1] = (byte) (v >>> 16);
        out[at + 2] = (byte) (v >>> 8);
        out[at + 3] = (byte) v;
    }
}
