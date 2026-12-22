//! Go Live, on the Studio page's state: what a broadcast would send and where, and why there can be
//! none. The page asks (`StudioState::go_live`, pages/studio.rs) and the engine loop, which owns the
//! publisher beside the renderer, starts it (`pump_live_broadcast`, src/engine/ipc.rs).

use crate::gui::StudioState;
use crate::net::live::LiveConfig;

/// The one platform a broadcast can go to today (data/studio/streaming_config.json names the rest).
pub const SENDS_TO: &str = "HumanityOS Server";

impl StudioState {
    /// Go Live was pressed: ask the engine for a broadcast. The engine loop owns the publisher (it sits
    /// next to the renderer) and picks the request up on the next frame. A platform that is not built
    /// starts nothing and says so.
    pub fn go_live(&mut self, now: f64) {
        self.broadcast_error.clear();
        if let Err(why) = self.live_config() {
            self.broadcast_error = why;
            return;
        }
        self.is_live = true;
        self.is_paused = false;
        self.live_start_time = now;
        self.broadcast_request = Some(true);
    }

    /// What a broadcast started now would send, and where; or why there can be none, in words.
    pub fn live_config(&self) -> Result<LiveConfig, String> {
        if self.stream_platform != SENDS_TO {
            return Err(humanity_core::i18n::tf("studio.platform_not_built", &[("platform", &self.stream_platform)]));
        }
        Ok(LiveConfig {
            // The Studio server field is a chat WS URL ("wss://host/ws"); the live publisher wants the
            // plain origin.
            server: self
                .stream_server_url
                .trim_end_matches('/')
                .trim_end_matches("/ws")
                .replace("wss://", "https://")
                .replace("ws://", "http://"),
            title: self.stream_title.clone(),
            // Empty = the relay binds the default #live-<name> room. A picker at Go Live is the next
            // rung of the studio-watch plan.
            chat: String::new(),
            // Parse the height out of the "WIDTHxHEIGHT" picker value rather than prefix-matching a
            // fixed list (the old match silently mapped 1080p, 1440p, and 4K all to 720).
            target_height: LiveConfig::height_from_resolution(&self.stream_resolution),
            // MJPEG has no rate controller: you set image quality and the bitrate falls out of it. So
            // map the operator's kbps target onto a JPEG quality, clamped to a sane band (below ~45 it
            // looks like a fax, above ~92 the file size explodes for no visible gain). A real rate
            // controller comes with the H.264 encoder.
            quality: (40 + self.stream_bitrate / 120).clamp(45, 92) as u8,
            fps: self.stream_fps.clamp(5, 30),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// BUG-622: with a platform that is not built, Go Live asks for no broadcast and says why, and there
    /// is nothing a publisher could be started with. Seen red (2026-12-22, on GitHub, run 51087413329)
    /// without the platform check: "Twitch: nothing is asked for", a broadcast asked for and live.
    #[test]
    fn bug_622_a_platform_that_is_not_built_starts_no_broadcast() {
        for platform in ["Twitch", "Custom RTMP", ""] {
            let mut s = StudioState::default();
            s.stream_platform = platform.into();
            s.go_live(5.0);
            assert_eq!((s.broadcast_request, s.is_live), (None, false), "{platform}: nothing is asked for");
            assert!(s.broadcast_error.contains(platform) && s.broadcast_error.contains(SENDS_TO), "{platform}: it says why: {}", s.broadcast_error);
            assert!(s.live_config().is_err(), "{platform}: and a publisher has nothing to start with");
        }
    }

    /// Go Live to the built platform sends the title as typed, to the server's plain address.
    #[test]
    fn go_live_to_the_server_sends_the_title_as_typed() {
        let mut s = StudioState::default();
        s.broadcast_error = "an old one".into();
        s.stream_title = "Repotting tomatoes".into();
        s.stream_server_url = "wss://relay.example/ws".into();
        s.go_live(5.0);
        assert_eq!((s.broadcast_request, s.is_live, s.broadcast_error.as_str()), (Some(true), true, ""));
        let cfg = s.live_config().expect("the built platform");
        assert_eq!((cfg.server.as_str(), cfg.title.as_str()), ("https://relay.example", "Repotting tomatoes"));
        assert_eq!((cfg.target_height, cfg.fps, cfg.quality), (1080, 30, 69));
    }
}
