//! Calls and voice: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.calls.<field>`. The area's fields, as the design's sort names them: Calls and voice.

#[allow(unused_imports)]
use crate::gui::*;

pub struct CallsArea {
    /// Native WebRTC DataChannel P2P manager handle (increment 1). Lazily
    /// started after the WS connect/identify so we have our pubkey hex. `None`
    /// until then. Native-only — relay/wasm builds don't open peer channels.
    #[cfg(feature = "native")]
    pub webrtc: Option<crate::net::webrtc::WebrtcHandle>,
    /// DEV: the peer pubkey hex the chat page armed a P2P self-test for. When
    /// the channel to this peer opens, `lib.rs` auto-sends "native p2p test".
    /// Cleared is fine to leave; it just gates the one-shot test send. inc-1
    /// transport proof only — not user-facing UI.
    #[cfg(feature = "native")]
    pub webrtc_test_peer: Option<String>,
    /// The unfinished-software warning muted for a while (gui/bottom_strip/mute.rs; AppConfig
    /// `wip_mute` keeps one with a time, never one for this session).
    pub wip_mute: Option<bottom_strip::WipMute>,
    /// Settings audio (v0.485). mic_test_active is the toggle: while true, lib.rs
    /// keeps a mic to Opus to speaker loopback running so you can confirm audio
    /// works. The device fields are the chosen input/output (empty = system
    /// default); the *_devices lists are cached (enumerating cpal every frame is
    /// slow), refreshed on demand. mic_meter is a decayed level for the meter.
    pub mic_test_active: bool,
    pub mic_meter: f32,
    /// Previous mic_test_active, so lib.rs starts/stops the loopback only on the
    /// toggle EDGE (not every frame, which would spin-retry a failing start).
    pub mic_test_prev: bool,
    /// Mic input gain, 1.0 = 100%. Range 0.0..=2.0 (200%).
    pub voice_gain: f32,
    /// Noise filter applied to the mic before encode.
    pub voice_filter_mode: crate::net::voice::VoiceFilterMode,
    /// Echo cancelling for calls (2026-12-02): on unless the person turns it off. Not used on
    /// Android, where the phone cancels echo itself (`net::voice::OWN_ECHO_CANCELLER`).
    pub voice_echo_cancel: bool,
    /// When the mic is actually transmitted (open mic / PTT / VAD / push-to-mute).
    pub voice_transmit_mode: crate::net::voice::VoiceTransmitMode,
    /// Voice-activation RMS threshold (0.0..=1.0).
    pub voice_vad_threshold: f32,
    /// Runtime: is the push key (the `push_to_talk` binding) held this frame? Set by the key
    /// handler; gates transmit for PTT / push-to-mute. Not persisted.
    pub voice_ptt_held: bool,
    /// Count of inbound voice Opus frames received (Phase C diagnostics, v0.492).
    /// Proves audio is flowing over the WebRTC pipe before playback (Phase D).
    pub voice_rx_frames: u64,
    /// The numeric id of the voice room we are currently joined to, if any
    /// (Phase C, v0.492). Drives the roster-based WebRTC offer logic.
    pub voice_active_room: Option<String>,
    /// Whether we have already offered to the incumbents present in our first
    /// roster after joining. Per the web's "newcomer offers, incumbents wait"
    /// rule, we offer to the peers present at our join, and let later joiners
    /// offer to us. Reset on each join. (Phase C, v0.492.)
    pub voice_incumbents_captured: bool,
    /// Peers whose voice WebRTC transport is connected (Phase D, v0.494). We send
    /// our captured mic Opus to each of these. Populated on VoiceConnected,
    /// cleared on Closed / leave.
    pub voice_connected_peers: std::collections::HashSet<String>,
    /// Connected people who are off the voice room's list, and since when: hung up on when they do
    /// not come back (engine/voice_roster.rs).
    pub voice_off_list: std::collections::HashMap<String, std::time::Instant>,
    /// People in the voice room whose connection was lost, and when to dial them again
    /// (engine/voice_roster.rs).
    pub voice_redial: std::collections::HashMap<String, std::time::Instant>,
    /// Previous "joined to a voice room" state, so lib.rs starts/stops the live
    /// voice session only on the edge. (Phase D, v0.494.)
    pub voice_session_prev: bool,
    /// Incoming 1:1 voice call ringing: `(peer pubkey hex, display name)`.
    /// Set when a `voice_call ring` arrives; the chat page renders the
    /// Accept / Decline modal from this. (v0.703 — closes the parity bug
    /// where a web caller rang a native user forever.)
    pub call_incoming: Option<(String, String)>,
    /// Active 1:1 call: `(peer pubkey hex, display name)`. While set, the
    /// live voice session runs (same pump as voice rooms) and the chat page
    /// shows the in-call bar with Hang up.
    pub call_active: Option<(String, String)>,
    /// Since when the active call has had no connection, after one that worked
    /// (engine/call_again.rs).
    pub call_lost_since: Option<std::time::Instant>,
    /// The server whose chat connection dropped during the active call, until it says the call is open
    /// on a new one (engine/call_again.rs).
    pub call_away: Option<String>,
    /// Outgoing 1:1 call we placed, waiting for the peer to accept:
    /// `(peer pubkey hex, display name)`. On their `accept` we create the
    /// WebRTC offer and move to `call_active`; on `reject` / timeout we
    /// clear it. (v0.705 — native-initiated calls.)
    pub call_outgoing: Option<(String, String)>,
    /// Ring-out deadline: if the peer hasn't accepted by this instant we
    /// auto-cancel (matches the web's 30 s setTimeout). Not serialized.
    pub call_outgoing_deadline: Option<std::time::Instant>,
    /// Mic muted during a 1:1 call: the voice pump skips sending our Opus
    /// while true (the peer still reaches us; we just stop transmitting).
    pub call_muted: bool,
    /// A call waiting on what this device can do before it starts (chat/call_gate.rs, 2026-11-30).
    pub call_gate: crate::gui::pages::chat::CallGate,
    /// Voice messages: the recording being made, the one being sent, the last one's line and the
    /// player rows (chat/voice_note.rs, 2026-12-08).
    pub voice_notes: crate::gui::pages::chat::VoiceNotes,
    /// Calls through the server (step E, 2026-10-09): the call or voice room whose credentials
    /// were asked for, and how far its connection through the server got (engine/call_relay.rs).
    pub call_relay: crate::net::call_relay::CallRelayUi,
}

impl Default for CallsArea {
    fn default() -> Self {
        Self {
            #[cfg(feature = "native")]
            webrtc: None,
            #[cfg(feature = "native")]
            webrtc_test_peer: None,
            wip_mute: None,
            mic_test_active: false,
            mic_meter: 0.0,
            mic_test_prev: false,
            voice_gain: 1.0,
            voice_filter_mode: crate::net::voice::VoiceFilterMode::default(),
            voice_echo_cancel: true,
            voice_transmit_mode: crate::net::voice::VoiceTransmitMode::default(),
            voice_vad_threshold: 0.05,
            voice_ptt_held: false,
            voice_rx_frames: 0,
            voice_active_room: None,
            voice_incumbents_captured: false,
            voice_connected_peers: std::collections::HashSet::new(),
            voice_off_list: std::collections::HashMap::new(),
            voice_redial: std::collections::HashMap::new(),
            voice_session_prev: false,
            call_incoming: None,
            call_active: None,
            call_lost_since: None,
            call_away: None,
            call_outgoing: None,
            call_outgoing_deadline: None,
            call_muted: false,
            call_gate: Default::default(),
            voice_notes: Default::default(),
            call_relay: Default::default(),
        }
    }
}
