//! Which graphics adapter draws the app's pages, and the words when none can (2026-11-30, the
//! village pilot's gap C9, docs/design/mobile-pilot.md; docs/design/platforms.md, Android).
//!
//! WHY. Until this day the pages asked wgpu for ONE adapter (`request_adapter`, the fastest kind
//! first) and then for wgpu's standard limits on it, and both ended in an `expect`: a phone whose
//! driver offered nothing fitting, or an adapter whose limits fall short of the standard set (the
//! cheaper and older phone chips a village has), stopped the app with nothing on the screen. That
//! breaks the hardware-notice rule (CLAUDE.md, operator 2026-11-08: "We should make sure that we
//! clearly notice and inform users when they have a GPU or whatever that can't run something we're
//! incorporating").
//!
//! WHAT. egui draws every page with very little: the WebGL2 level of wgpu's limits
//! (`Limits::downlevel_webgl2_defaults`, the set egui itself runs on in a browser). Only the 3D
//! world needs the standard set. So every adapter the driver offers is looked at
//! ([`AdapterFacts`]), ranked ([`ranked`]: real graphics before a software renderer, the standard
//! limits before the light ones, Vulkan, Direct3D 12 and Metal before OpenGL, then the fastest kind
//! first, as wgpu's own choice did), and the pages open on the first one whose device starts. A
//! light adapter draws the pages and no 3D world ([`Tier::Light`]). On Android and Linux a second
//! pass asks OpenGL (ES 3.0 and later) when Vulkan offered nothing that worked ([`backend_passes`]):
//! that brings in phones whose Vulkan driver is missing, broken or too small, which OpenGL ES 3.0
//! (the version every phone that can run Android 8 has in practice) still covers. When nothing works
//! at all, [`words`] says what the app needs, what this device offered and why each fell short, and
//! what works instead (the website chat, with its address), and engine/no_gpu.rs puts it on the
//! screen without a GPU (Android's own dialog on a phone).
//!
//! Pure: no adapter, no device, no window, so every rule is a host test (the bottom of the file).

/// What the app knows about one adapter the driver offered.
#[derive(Clone, Debug, PartialEq)]
pub struct AdapterFacts {
    /// The adapter's own name ("Adreno (TM) 610", "NVIDIA GeForce RTX 4070").
    pub name: String,
    pub backend: wgpu::Backend,
    pub device_type: wgpu::DeviceType,
    /// It can draw on the app's window.
    pub presents: bool,
    /// Its limits hold wgpu's standard set (what the 3D world's renderer asks for).
    pub standard: bool,
    /// Its limits hold the light set (wgpu's WebGL2 defaults): all egui needs for the pages.
    pub light: bool,
    /// The first limit that kept it from the standard set, for the log (`max_storage_buffers_per_shader_stage 4 < 8`).
    pub short_of: Option<String>,
}

/// What an adapter is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tier {
    /// wgpu's standard limits: the pages and, on a desktop, the 3D world.
    Standard,
    /// The light limits only (WebGL2's): the pages, and no 3D world on this device.
    Light,
}

impl Tier {
    /// The limits to ask the device for on an adapter whose own limits are `adapter`: the tier's set,
    /// with the texture sizes (and, for the standard set, the buffer size) the adapter really has,
    /// so huge pictures and the star catalogue follow the hardware (pages_gpu.rs says why).
    pub fn limits(self, adapter: &wgpu::Limits) -> wgpu::Limits {
        match self {
            Tier::Standard => {
                let mut l = wgpu::Limits::default().using_resolution(adapter.clone());
                l.max_buffer_size = adapter.max_buffer_size;
                l
            }
            Tier::Light => wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.clone()),
        }
    }
}

/// One adapter to try, and what to ask it for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    /// Its place in the list the facts came in.
    pub index: usize,
    pub tier: Tier,
}

/// One adapter that was offered, and what became of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tried {
    pub facts: AdapterFacts,
    /// The driver refused to start its device (the error, for the log); `None` when it was never
    /// tried (it fell short before that) or was not reached.
    pub refused: Option<String>,
}

/// No adapter could draw the pages: everything each pass offered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoGpu {
    pub tried: Vec<Tried>,
}

/// The facts of a real adapter: whether it presents on `surface`, and which limit sets it holds.
pub fn facts_of(adapter: &wgpu::Adapter, surface: &wgpu::Surface<'_>) -> AdapterFacts {
    let info = adapter.get_info();
    let limits = adapter.limits();
    let mut short_of = None;
    Tier::Standard.limits(&limits).check_limits_with_fail_fn(&limits, true, |name, want, have| {
        short_of = Some(format!("{name} {have} < {want}"));
    });
    AdapterFacts {
        name: info.name,
        backend: info.backend,
        device_type: info.device_type,
        presents: adapter.is_surface_supported(surface),
        standard: short_of.is_none(),
        light: Tier::Light.limits(&limits).check_limits(&limits),
        short_of,
    }
}

/// The adapters worth trying, best first (the module docs): only those that present on the window
/// and hold at least the light limits, each with the tier to ask it for.
pub fn ranked(adapters: &[AdapterFacts]) -> Vec<Pick> {
    let mut picks: Vec<(u8, u8, u8, u8, Pick)> = adapters
        .iter()
        .enumerate()
        .filter(|(_, f)| f.presents && (f.standard || f.light))
        .map(|(index, f)| {
            let tier = if f.standard { Tier::Standard } else { Tier::Light };
            let software = (f.device_type == wgpu::DeviceType::Cpu) as u8;
            (software, (tier == Tier::Light) as u8, backend_rank(f.backend), type_rank(f.device_type), Pick { index, tier })
        })
        .collect();
    picks.sort_by_key(|&(software, light, backend, kind, pick)| (software, light, backend, kind, pick.index));
    picks.into_iter().map(|p| p.4).collect()
}

/// Vulkan, Direct3D 12 and Metal before OpenGL: the backends the renderer is written and tested on.
fn backend_rank(b: wgpu::Backend) -> u8 {
    match b {
        wgpu::Backend::Vulkan | wgpu::Backend::Dx12 | wgpu::Backend::Metal => 0,
        wgpu::Backend::Gl => 1,
        _ => 2,
    }
}

/// The fastest kind first, as wgpu's own choice for `PowerPreference::HighPerformance` orders them.
fn type_rank(t: wgpu::DeviceType) -> u8 {
    match t {
        wgpu::DeviceType::DiscreteGpu => 0,
        wgpu::DeviceType::IntegratedGpu => 1,
        wgpu::DeviceType::Other => 2,
        wgpu::DeviceType::VirtualGpu => 3,
        wgpu::DeviceType::Cpu => 4,
    }
}

/// The backends to ask, one pass after another, until one pass opens the pages (the module docs).
/// Windows asks Direct3D 12 only (renderer/mod.rs `native_pages_gpu` says why Vulkan stays out
/// there; Windows always has Microsoft's software renderer, WARP, as its last adapter). Elsewhere
/// Vulkan (Metal on Apple) first, then OpenGL in a pass of its own, so a phone that works on Vulkan
/// today never has an OpenGL surface made on its window.
pub fn backend_passes(windows: bool) -> Vec<wgpu::Backends> {
    if windows {
        vec![wgpu::Backends::DX12]
    } else {
        vec![wgpu::Backends::VULKAN | wgpu::Backends::METAL, wgpu::Backends::GL]
    }
}

/// Whether the 3D world can be drawn on what opened: real graphics with the standard limits.
pub fn world_drawable(facts: &AdapterFacts, tier: Tier) -> bool {
    tier == Tier::Standard && facts.device_type != wgpu::DeviceType::Cpu
}

/// A backend's name as a person may meet it in a phone's or a card's specifications.
#[cfg(feature = "native")]
fn backend_name(b: wgpu::Backend) -> &'static str {
    match b {
        wgpu::Backend::Vulkan => "Vulkan",
        wgpu::Backend::Dx12 => "Direct3D 12",
        wgpu::Backend::Metal => "Metal",
        wgpu::Backend::Gl => {
            if cfg!(any(target_os = "android", target_os = "ios")) {
                "OpenGL ES"
            } else {
                "OpenGL"
            }
        }
        _ => "other",
    }
}

/// Why one offered adapter could not draw the pages, in words (the words are a native build's:
/// the relay compiles this renderer module without them) (data/i18n/en.json, `device.gpu_*`).
#[cfg(feature = "native")]
fn why(t: &Tried) -> String {
    let f = &t.facts;
    let name: &dyn std::fmt::Display = &f.name;
    let backend: &dyn std::fmt::Display = &backend_name(f.backend);
    let vars = [("name", name), ("backend", backend)];
    let key = if !f.presents {
        "device.gpu_cannot_present"
    } else if !(f.standard || f.light) {
        "device.gpu_too_little"
    } else {
        "device.gpu_refused"
    };
    humanity_core::i18n::tf(key, &vars)
}

/// What the screen says when no adapter could draw the pages (engine/no_gpu.rs shows it).
#[cfg(feature = "native")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoGpuWords {
    pub title: String,
    pub body: String,
    /// The button that opens the website chat in the browser.
    pub open: String,
    pub close: String,
    /// The website chat's address the open button goes to.
    pub website: String,
}

/// The words for `none`: what the app needs, what this device offered and why each fell short,
/// and what works instead, the website chat at `website` (the hardware-notice rule's three parts).
/// `phone` picks the phone's words or the desktop's.
#[cfg(feature = "native")]
pub fn words(none: &NoGpu, phone: bool, website: &str) -> NoGpuWords {
    use humanity_core::i18n::{t, tf};
    let offered = if none.tried.is_empty() {
        t("device.gpu_none").to_string()
    } else {
        none.tried.iter().map(why).collect::<Vec<_>>().join("; ")
    };
    let body_key = if phone { "device.no_gpu_body_phone" } else { "device.no_gpu_body_desktop" };
    NoGpuWords {
        title: t("device.no_gpu_title").to_string(),
        body: tf(body_key, &[("offered", &offered), ("website", &website)]),
        open: t("device.no_gpu_open").to_string(),
        close: t("device.no_gpu_close").to_string(),
        website: website.to_string(),
    }
}

/// One line for the log: each adapter with its backend, kind, and why it fell short.
pub fn log_line(none: &NoGpu) -> String {
    if none.tried.is_empty() {
        return "no adapter offered".into();
    }
    none.tried
        .iter()
        .map(|t| {
            let f = &t.facts;
            let state = match (&t.refused, f.presents, f.standard, f.light) {
                (Some(e), ..) => format!("device refused: {e}"),
                (None, false, ..) => "cannot present on the window".to_string(),
                (None, true, false, false) => format!("below the light limits ({})", f.short_of.as_deref().unwrap_or("?")),
                _ => "not reached".to_string(),
            };
            format!("{} ({:?}, {:?}): {state}", f.name, f.backend, f.device_type)
        })
        .collect::<Vec<_>>()
        .join("; ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adapter(name: &str, backend: wgpu::Backend, kind: wgpu::DeviceType, presents: bool, standard: bool, light: bool) -> AdapterFacts {
        AdapterFacts {
            name: name.into(),
            backend,
            device_type: kind,
            presents,
            standard,
            light: light || standard,
            short_of: (!standard).then(|| "max_storage_buffers_per_shader_stage 4 < 8".into()),
        }
    }

    use wgpu::Backend::{Dx12, Gl, Vulkan};
    use wgpu::DeviceType::{Cpu, DiscreteGpu, IntegratedGpu};

    /// The desktop the operator has: the RTX first, as wgpu's own choice picked it, and Windows'
    /// software renderer last. Seen red 2026-11-30 with `ranked` returning the list in its given
    /// order: "the graphics card before the software renderer" (WARP came first).
    #[test]
    fn a_desktop_picks_its_graphics_card_and_keeps_the_software_renderer_last() {
        let list = [
            adapter("Microsoft Basic Render Driver", Dx12, Cpu, true, true, true),
            adapter("Intel(R) UHD Graphics 630", Dx12, IntegratedGpu, true, true, true),
            adapter("NVIDIA GeForce RTX 4070", Dx12, DiscreteGpu, true, true, true),
        ];
        let picks = ranked(&list);
        assert_eq!(picks.iter().map(|p| p.index).collect::<Vec<_>>(), vec![2, 1, 0], "the graphics card before the software renderer");
        assert!(picks.iter().all(|p| p.tier == Tier::Standard));
    }

    /// A cheap phone whose Vulkan driver falls short of the standard limits: it still draws the
    /// pages, on the light limits, rather than stopping at the device request. Seen red 2026-11-30
    /// with `ranked` keeping only standard adapters: an empty list.
    #[test]
    fn a_phone_short_of_the_standard_limits_draws_the_pages_light() {
        let list = [adapter("Mali-T720", Vulkan, IntegratedGpu, true, false, true)];
        assert_eq!(ranked(&list), vec![Pick { index: 0, tier: Tier::Light }]);
        assert!(!world_drawable(&list[0], Tier::Light), "no 3D world on the light limits");
    }

    /// Standard before light, Vulkan before OpenGL, a software renderer after every real chip, and
    /// an adapter that cannot draw on the window, or holds not even the light limits, never tried.
    /// Seen red 2026-11-30 with `ranked` unsorted and keeping only standard adapters: [0, 5], not
    /// [5, 2, 1, 0].
    #[test]
    fn the_order_and_what_is_left_out() {
        let list = [
            adapter("SwiftShader", Vulkan, Cpu, true, true, true),
            adapter("Adreno GL", Gl, IntegratedGpu, true, false, true),
            adapter("Adreno Vulkan light", Vulkan, IntegratedGpu, true, false, true),
            adapter("Offscreen only", Vulkan, DiscreteGpu, false, true, true),
            adapter("Too small", Vulkan, IntegratedGpu, true, false, false),
            adapter("Adreno Vulkan", Vulkan, IntegratedGpu, true, true, true),
        ];
        let order: Vec<usize> = ranked(&list).iter().map(|p| p.index).collect();
        assert_eq!(order, vec![5, 2, 1, 0], "standard, then light Vulkan, light OpenGL, then software");
    }

    /// Windows asks Direct3D 12 only; everywhere else Vulkan first and OpenGL in a pass of its own.
    /// Seen red 2026-11-30 with one pass of Vulkan, Metal and OpenGL together: a length of 1.
    #[test]
    fn the_backend_passes() {
        assert_eq!(backend_passes(true), vec![wgpu::Backends::DX12]);
        let other = backend_passes(false);
        assert_eq!(other.len(), 2);
        assert!(other[0].contains(wgpu::Backends::VULKAN) && !other[0].contains(wgpu::Backends::GL));
        assert_eq!(other[1], wgpu::Backends::GL, "OpenGL only after Vulkan offered nothing that worked");
    }

    /// The light limits are within what egui runs on, and the standard ones keep the adapter's
    /// resolution and buffer size (what pages_gpu asked for before this day). Seen red 2026-11-30
    /// with the light tier asking for wgpu's `downlevel_defaults`: "the pages need no storage buffers".
    #[test]
    fn each_tier_asks_for_what_the_adapter_has() {
        let mut adapter_limits = wgpu::Limits::default();
        adapter_limits.max_texture_dimension_2d = 16384;
        adapter_limits.max_buffer_size = 1 << 34;
        let std = Tier::Standard.limits(&adapter_limits);
        assert_eq!(std.max_texture_dimension_2d, 16384);
        assert_eq!(std.max_buffer_size, 1 << 34);
        assert!(std.check_limits(&adapter_limits));
        let light = Tier::Light.limits(&adapter_limits);
        assert_eq!(light.max_storage_buffers_per_shader_stage, 0, "the pages need no storage buffers");
        assert_eq!(light.max_texture_dimension_2d, 16384, "pictures follow the hardware");
        // A phone chip with GLES 3.0-sized limits holds the light set.
        let gles = wgpu::Limits::downlevel_webgl2_defaults();
        assert!(Tier::Light.limits(&gles).check_limits(&gles));
        assert!(!Tier::Standard.limits(&gles).check_limits(&gles));
    }

    /// The words name what was offered and why each fell short, and the website chat's address, in
    /// the phone's words on a phone. Seen red 2026-11-30 with `words` leaving `{{offered}}` unfilled
    /// (the body held the placeholder, not "Adreno").
    #[cfg(feature = "native")]
    #[test]
    fn the_words_say_what_was_offered_and_what_works_instead() {
        let none = NoGpu {
            tried: vec![
                Tried { facts: adapter("Adreno (TM) 308", Vulkan, IntegratedGpu, true, false, false), refused: None },
                Tried { facts: adapter("Adreno (TM) 308", Gl, IntegratedGpu, true, false, true), refused: Some("Device lost".into()) },
                Tried { facts: adapter("Offscreen", Vulkan, IntegratedGpu, false, true, true), refused: None },
            ],
        };
        let w = words(&none, true, "https://village.example/chat");
        assert!(w.body.contains("Adreno (TM) 308 (Vulkan)"), "{}", w.body);
        assert!(w.body.contains(humanity_core::i18n::tf("device.gpu_too_little", &[("name", &"Adreno (TM) 308"), ("backend", &"Vulkan")]).as_str()));
        assert!(w.body.contains(humanity_core::i18n::tf("device.gpu_refused", &[("name", &"Adreno (TM) 308"), ("backend", &backend_name(Gl))]).as_str()));
        assert!(w.body.contains(humanity_core::i18n::tf("device.gpu_cannot_present", &[("name", &"Offscreen"), ("backend", &"Vulkan")]).as_str()));
        assert!(w.body.contains("https://village.example/chat"), "what works instead, with its address");
        assert!(!w.body.contains("{{"), "every placeholder filled: {}", w.body);
        assert_eq!(w.website, "https://village.example/chat");
        assert_ne!(w.body, words(&none, false, "https://village.example/chat").body, "a desktop has its own words");
        for s in [&w.title, &w.open, &w.close] {
            assert!(!s.is_empty() && !s.starts_with("device."), "a word, not its key: {s}");
        }
        // Nothing offered at all says so.
        let empty = words(&NoGpu::default(), true, "https://x.example/chat");
        assert!(empty.body.contains(humanity_core::i18n::t("device.gpu_none")), "{}", empty.body);
    }

    /// The log line names each adapter and why it fell short. Seen red 2026-11-30 with the refused
    /// adapter's reason left out of the line.
    #[test]
    fn the_log_line_names_each_shortfall() {
        let none = NoGpu {
            tried: vec![
                Tried { facts: adapter("A", Vulkan, IntegratedGpu, true, false, false), refused: None },
                Tried { facts: adapter("B", Gl, IntegratedGpu, true, false, true), refused: Some("lost".into()) },
            ],
        };
        let line = log_line(&none);
        assert!(line.contains("A (Vulkan, IntegratedGpu): below the light limits (max_storage_buffers_per_shader_stage 4 < 8)"), "{line}");
        assert!(line.contains("B (Gl, IntegratedGpu): device refused: lost"), "{line}");
    }
}
