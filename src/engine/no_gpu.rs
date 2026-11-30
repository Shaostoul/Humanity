//! No graphics adapter could draw even the pages (2026-11-30, the village pilot's gap C9,
//! docs/design/mobile-pilot.md; docs/design/platforms.md, Android).
//!
//! WHY. The pages asked for one adapter and stopped at an `expect` when none fitted: on a phone
//! that is a black screen and a closed app, nothing a person could act on, against the
//! hardware-notice rule (CLAUDE.md, operator 2026-11-08). renderer/gpu_choice.rs now tries every
//! adapter, on the light limits too and through OpenGL after Vulkan, so this is met only when
//! nothing the device offers can draw at all.
//!
//! WHAT. The words come from `gpu_choice::words`: what the app needs, what this device offered and
//! why each fell short, and what works instead, the website chat with its address (this server's,
//! the one the person chose, else the official one). With no GPU egui cannot draw them, so:
//! - on a phone, Android's own dialog shows them (android/java/.../NoGpu.java), with a button that
//!   opens the website chat in the phone's browser and one that closes the app. The event loop
//!   keeps running beneath it, and each time the app comes back onto the screen (from the browser,
//!   say) the dialog is shown again ([`show_again`], called by `resumed` in lib.rs);
//! - on a desktop the words go to the log and the console and the app ends. (Windows always has its
//!   software renderer as a last adapter, so a desktop meets this only with a broken driver.)

use std::sync::OnceLock;

use crate::renderer::gpu_choice::{self, NoGpu, NoGpuWords};

/// The words shown, once the app found it could not draw.
static STOPPED: OnceLock<NoGpuWords> = OnceLock::new();

/// Say on the screen that no adapter could draw (the module docs), and end the app on a desktop.
/// `server_url`: the server the person chose (the config's), for the website chat's address.
pub(crate) fn stop(event_loop: &winit::event_loop::ActiveEventLoop, none: &NoGpu, server_url: &str) {
    let words = gpu_choice::words(none, humanity_core::platform::device::phone(), &crate::gui::website_chat(server_url));
    log::error!("[Gpu] no adapter could draw the pages: {}", gpu_choice::log_line(none));
    log::error!("[Gpu] said on the screen: {} | {}", words.title, words.body);
    eprintln!("HumanityOS: {}\n\n{}", words.title, words.body);
    show(&words);
    let _ = STOPPED.set(words);
    if !cfg!(target_os = "android") {
        event_loop.exit();
    }
}

/// The app found it could not draw: `resumed` shows the words again instead of starting over.
pub(crate) fn stopped() -> bool {
    STOPPED.get().is_some()
}

/// Show the words again (a phone app back on the screen; Android's dialog was taken down by its
/// open button).
pub(crate) fn show_again() {
    if let Some(words) = STOPPED.get() {
        show(words);
    }
}

fn show(words: &NoGpuWords) {
    #[cfg(target_os = "android")]
    if let Err(e) = humanity_core::platform::android_jni::no_gpu_show(&words.title, &words.body, &words.open, &words.website, &words.close) {
        log::error!("[Gpu] could not show the words on the screen: {e}");
    }
    #[cfg(not(target_os = "android"))]
    let _ = words;
}

#[cfg(test)]
mod tests {
    /// The website chat is this server's own `/chat`, and the official server's when none is set.
    /// Seen red 2026-11-30 with `website_chat` returning the official address always:
    /// "the village's own server".
    #[test]
    fn the_website_chat_is_the_chosen_servers() {
        assert_eq!(crate::gui::website_chat("https://village.example:8443"), "https://village.example:8443/chat", "the village's own server");
        assert_eq!(crate::gui::website_chat("https://village.example/chat/general"), "https://village.example/chat");
        assert_eq!(crate::gui::website_chat(""), format!("{}/chat", crate::gui::OFFICIAL_SERVER));
    }
}
