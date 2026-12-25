//! A QUESTION IN THE SYSTEM'S OWN PLAIN WINDOW: no graphics card, no font, nothing of HumanityOS's own that a fault
//! could have taken along. And one line in as plain a window, while the big part is taken out ([`showing`]).

/// Ask `text` in the system's own plain window, with `buttons` (yes, no) or just OK. No is the answer Enter
/// gives. `Some(true)` for yes; `None` where the system has no such window.
#[cfg(windows)]
pub fn ask(title: &str, text: &str, buttons: Option<(&str, &str)>) -> Option<bool> {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(owner: *mut core::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    // MB_YESNO | MB_DEFBUTTON2, else MB_OK; MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST.
    let kind = if buttons.is_some() { 0x4 | 0x100 } else { 0 } | 0x30 | 0x1_0000 | 0x4_0000;
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide(title));
    // SAFETY: two zero-ended texts that live past the call; no owner window.
    let pressed = unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), kind) };
    (pressed != 0).then_some(pressed == 6) // IDYES
}

/// Do `work`, with `text` in a small plain window in the middle of the screen once it takes longer than a moment, so a
/// person who just opened HumanityOS sees that it is on its way.
#[cfg(windows)]
pub fn showing<T: Send>(text: &str, work: impl FnOnce() -> T + Send) -> T {
    use core::ffi::c_void;
    use std::time::{Duration, Instant};
    #[link(name = "user32")]
    extern "system" {
        fn CreateWindowExW(ex: u32, class: *const u16, text: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: *mut c_void, menu: *mut c_void, module: *mut c_void, given: *mut c_void) -> *mut c_void;
        fn DestroyWindow(window: *mut c_void) -> i32;
        fn SendMessageW(window: *mut c_void, message: u32, w: usize, l: isize) -> isize;
        fn PeekMessageW(message: *mut [u64; 6], window: *mut c_void, first: u32, last: u32, remove: u32) -> i32;
        fn DispatchMessageW(message: *const [u64; 6]) -> isize;
        fn GetSystemMetrics(index: i32) -> i32;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateFontW(h: i32, w: i32, e: i32, o: i32, weight: i32, i: u32, u: u32, s: u32, set: u32, op: u32, cp: u32, q: u32, pf: u32, face: *const u16) -> *mut c_void;
    }
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (class, text, face) = (wide("STATIC"), wide(text), wide("Segoe UI"));
    let nothing = std::ptr::null_mut();
    // SAFETY: Windows' own window class, and zero-ended texts that live past the calls. MSG is 48 bytes, as given. The
    // window is this thread's own, and it is gone before this returns. (The font goes with this short program.)
    let open = || unsafe {
        let (w, h) = (GetSystemMetrics(0), GetSystemMetrics(1));
        // One size for the letters and the window around them, so the line fits on a squarer screen and one on its side too.
        let size = h.min(w * 3 / 4);
        let (wide, high) = (size * 3 / 5, size / 10);
        // WS_POPUP | WS_VISIBLE | WS_BORDER | SS_CENTERIMAGE | SS_CENTER; WS_EX_TOPMOST | WS_EX_NOACTIVATE.
        let window = CreateWindowExW(0x0800_0008, class.as_ptr(), text.as_ptr(), 0x9080_0201, (w - wide) / 2, (h - high) / 2, wide, high, nothing, nothing, nothing, nothing);
        SendMessageW(window, 0x30, CreateFontW(-size / 54, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr()) as usize, 1); // WM_SETFONT
        window
    };
    std::thread::scope(|threads| {
        let working = threads.spawn(work);
        let begun = Instant::now();
        let mut window = nothing;
        while !working.is_finished() {
            if window.is_null() && begun.elapsed() > Duration::from_millis(300) {
                window = open();
            }
            let mut message = [0u64; 6];
            // SAFETY: as above.
            while unsafe { PeekMessageW(&mut message, nothing, 0, 0, 1) } != 0 {
                unsafe { DispatchMessageW(&message) };
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        if !window.is_null() {
            unsafe { DestroyWindow(window) };
        }
        working.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// As on Windows, through what macOS always has: AppleScript's `display dialog`, the words given as arguments.
#[cfg(target_os = "macos")]
pub fn ask(title: &str, text: &str, buttons: Option<(&str, &str)>) -> Option<bool> {
    let script = match buttons {
        Some(_) => "display dialog (item 2 of argv) with title (item 1 of argv) buttons {item 3 of argv, item 4 of argv} default button 2 with icon caution",
        None => "display dialog (item 2 of argv) with title (item 1 of argv) buttons {\"OK\"} default button 1 with icon caution",
    };
    let (yes, no) = buttons.unwrap_or_default();
    let out = std::process::Command::new("osascript")
        .args(["-e", "on run argv", "-e", script, "-e", "end run", title, text, yes, no])
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&out.stdout);
    out.status.success().then(|| buttons.is_some() && said.trim().ends_with(yes))
}

/// As on Windows, through the desktop's own small tool, GNOME's `zenity` or KDE's `kdialog`, whichever is there.
/// In kdialog's own window with two buttons Enter is always Yes, so there the two answers are a list with No
/// chosen (seen 2026-12-23).
#[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
pub fn ask(title: &str, text: &str, buttons: Option<(&str, &str)>) -> Option<bool> {
    // Both tools end with 0 for OK and 1 for the other button or a closed window; anything else (no such tool, no
    // display, an option it does not know) is no answer. What they print is the chosen row of a list.
    let run = |tool: &str, args: &[&str]| {
        let out = std::process::Command::new(tool).args(args).stderr(std::process::Stdio::null()).output().ok()?;
        matches!(out.status.code(), Some(0 | 1)).then(|| (out.status.success(), String::from_utf8_lossy(&out.stdout).trim().to_string()))
    };
    match buttons {
        Some((yes, no)) => run("zenity", &["--question", "--no-markup", "--default-cancel", "--width=520", "--title", title, "--text", text, "--ok-label", yes, "--cancel-label", no])
            .map(|(ok, _)| ok)
            .or_else(|| run("kdialog", &["--title", title, "--radiolist", text, "no", no, "on", "yes", yes, "off"]).map(|(ok, chosen)| ok && chosen == "yes")),
        None => run("zenity", &["--warning", "--no-markup", "--width=520", "--title", title, "--text", text])
            .or_else(|| run("kdialog", &["--title", title, "--sorry", text]))
            .map(|_| false),
    }
}

/// A phone never comes here: Android installs and keeps its programs.
#[cfg(target_os = "android")]
pub fn ask(_title: &str, _text: &str, _buttons: Option<(&str, &str)>) -> Option<bool> {
    None
}
