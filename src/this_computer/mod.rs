//! What this computer is and what is plugged into it (2026-12-24; the operator: "Could add a third
//! column for specs on the device, like my PC and its connected peripherals and what not."): the
//! Apps page's right column (gui/pages/apps/computer.rs, docs/design/apps-page.md).
//!
//! ONE READER FOR EACH FACT. Memory, processor cores, the graphics card and free space come from
//! the reader Settings > AI already uses (`crate::ai::hardware`, the hardware-notice rule), never
//! read a second way here. This adds what that one has no need of: the processor's name, the
//! system's name, each drive, each screen, and what is plugged in.
//!
//! READ ONLY, on the page's worker thread, when the page opens and on Refresh: nothing is kept
//! between reads (the no-caches rule), nothing is changed, and NOTHING READ HERE LEAVES THIS
//! COMPUTER: it is drawn for the person sitting at it and is in no file, message or request.

use regex::{Regex, RegexBuilder};
use serde::Deserialize;

use crate::ai::hardware::{self, Hardware};

#[cfg(target_os = "linux")]
mod linux_read;
#[cfg(windows)]
mod windows_read;

#[cfg(target_os = "linux")]
use linux_read as system_read;
#[cfg(windows)]
use windows_read as system_read;

/// One drive with a letter (or, on Linux, a mounted disk).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Drive {
    /// "C:", or where it is mounted.
    pub place: String,
    /// The name the person gave it, when it has one.
    pub name: Option<String>,
    pub free_mb: u64,
    pub total_mb: u64,
}

/// One screen.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Screen {
    /// Its maker's name for it, when it says one.
    pub name: Option<String>,
    pub width: u32,
    pub height: u32,
    /// How many times a second it draws.
    pub hz: Option<u32>,
}

/// The kinds of thing plugged in, in the order shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DeviceKind {
    Keyboard,
    Mouse,
    Controller,
    Microphone,
    Speaker,
    Camera,
    Printer,
}

impl DeviceKind {
    pub const ALL: [DeviceKind; 7] = [DeviceKind::Keyboard, DeviceKind::Mouse, DeviceKind::Controller, DeviceKind::Microphone, DeviceKind::Speaker, DeviceKind::Camera, DeviceKind::Printer];
}

/// One thing plugged in, by the name it gives itself.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Device {
    pub kind: DeviceKind,
    pub name: String,
}

/// One reading of this computer.
#[derive(Debug, Clone, PartialEq)]
pub struct ThisComputer {
    /// "Windows 11 Home".
    pub system: Option<String>,
    /// The processor's own name.
    pub processor: Option<String>,
    /// Memory, cores, graphics card (ai/hardware.rs, the one reader of them).
    pub hardware: Hardware,
    pub drives: Vec<Drive>,
    pub screens: Vec<Screen>,
    /// By kind, then by name.
    pub devices: Vec<Device>,
}

impl ThisComputer {
    /// The names of what is plugged in of `kind`.
    pub fn of(&self, kind: DeviceKind) -> impl Iterator<Item = &str> {
        self.devices.iter().filter(move |d| d.kind == kind).map(|d| d.name.as_str())
    }
}

/// Read this computer now (slow enough to belong on a worker thread).
pub fn read() -> ThisComputer {
    #[cfg(any(windows, target_os = "linux"))]
    {
        crate::games::note_disk_read();
        let rules = Rules::load(&humanity_core::storage::data_dir());
        ThisComputer {
            system: system_read::system(),
            processor: system_read::processor().map(|p| plain_processor(&p)).filter(|p| !p.is_empty()),
            hardware: hardware::read(),
            drives: system_read::drives(),
            screens: system_read::screens(),
            devices: tidy(system_read::devices(), &rules),
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    ThisComputer { system: None, processor: None, hardware: hardware::read(), drives: Vec::new(), screens: Vec::new(), devices: Vec::new() }
}

/// What the column leaves out, as `data/external/this_computer.json` holds it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub not_printers: Vec<String>,
}

impl Rules {
    pub fn load(data: &std::path::Path) -> Self {
        humanity_core::embedded_data::load_text_or_embedded(data, "external/this_computer.json", |text: &str| serde_json::from_str(text).map_err(|e| e.to_string())).unwrap_or_default()
    }
}

/// One device as the system lists it, before the same thing listed twice is made one.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Found {
    pub kind: DeviceKind,
    pub name: String,
    /// Which physical thing it is a part of, when the system says.
    pub container: Option<u128>,
    /// A printer's port ("USB001", "PORTPROMPT:").
    pub port: Option<String>,
}

/// The things plugged in, each once under each kind it is, by kind and then by name:
/// - a printer that prints to no paper is left out (the rules);
/// - one thing in one container counts once a kind, and a game controller's own buttons are no
///   keyboard or mouse;
/// - a mouse with extra buttons is listed as a keyboard too, and a keyboard with a volume wheel as
///   a mouse: one that calls itself the other is left out when a real one is there, and so is one
///   that is both when something plugged in is only the one of them.
pub(crate) fn tidy(found: Vec<Found>, rules: &Rules) -> Vec<Device> {
    let not_printers: Vec<Regex> = rules.not_printers.iter().filter_map(|r| RegexBuilder::new(r).case_insensitive(true).build().ok()).collect();
    let controllers: Vec<u128> = found.iter().filter(|f| f.kind == DeviceKind::Controller).filter_map(|f| f.container).collect();
    let mut kept: Vec<Found> = Vec::new();
    for f in found {
        let name = f.name.trim();
        let no_paper = f.kind == DeviceKind::Printer && not_printers.iter().any(|r| r.is_match(name) || f.port.as_deref().is_some_and(|p| r.is_match(p)));
        let of_a_controller = matches!(f.kind, DeviceKind::Keyboard | DeviceKind::Mouse) && f.container.is_some_and(|c| controllers.contains(&c));
        let again = matches!(f.kind, DeviceKind::Keyboard | DeviceKind::Mouse | DeviceKind::Controller | DeviceKind::Camera)
            && kept.iter().any(|k| k.kind == f.kind && if f.container.is_some() { k.container == f.container } else { k.name == name });
        if !name.is_empty() && !no_paper && !of_a_controller && !again {
            kept.push(Found { name: name.to_string(), ..f });
        }
    }
    let says = |f: &Found, word: &str| f.name.to_lowercase().contains(word);
    for (kind, other) in [(DeviceKind::Keyboard, "mouse"), (DeviceKind::Mouse, "keyboard")] {
        if kept.iter().any(|f| f.kind == kind && !says(f, other)) {
            kept.retain(|f| f.kind != kind || !says(f, other));
        }
    }
    let (keyboards, mice): (Vec<_>, Vec<_>) = (kept.iter().filter(|f| f.kind == DeviceKind::Keyboard).map(|f| f.container).collect(), kept.iter().filter(|f| f.kind == DeviceKind::Mouse).map(|f| f.container).collect());
    let only = |a: &[Option<u128>], b: &[Option<u128>]| a.iter().any(|c| c.is_none() || !b.contains(c));
    let (a_keyboard, a_mouse) = (only(&keyboards, &mice), only(&mice, &keyboards));
    if a_keyboard != a_mouse {
        let (is_not, is) = if a_keyboard { (DeviceKind::Keyboard, &mice) } else { (DeviceKind::Mouse, &keyboards) };
        kept.retain(|f| f.kind != is_not || f.container.is_none() || !is.contains(&f.container));
    }
    let mut out: Vec<Device> = kept.into_iter().map(|f| Device { kind: f.kind, name: f.name }).collect();
    out.sort_by_cached_key(|d| (d.kind, d.name.to_lowercase()));
    out
}

/// A microphone's or speaker's name without the number Windows puts before a second one of a kind:
/// "Mic (3- USB Audio)" is "Mic (USB Audio)".
#[cfg_attr(not(windows), allow(dead_code))]
fn plain_sound(name: &str) -> String {
    let Some((before, rest)) = name.split_once('(') else { return name.to_string() };
    match rest.split_once("- ") {
        Some((n, after)) if !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()) => format!("{before}({after}"),
        _ => name.to_string(),
    }
}

/// A processor's name without its maker's marks: "Intel(R) Core(TM) i5-9400 CPU @ 2.90GHz" is
/// "Intel Core i5-9400".
fn plain_processor(name: &str) -> String {
    let name = name.replace("(R)", "").replace("(TM)", "").replace("(tm)", "");
    let name = name.split(" @ ").next().unwrap_or_default();
    name.split_whitespace().filter(|w| *w != "CPU").collect::<Vec<_>>().join(" ")
}

/// Windows' name as a person knows it. Windows 11 still writes "Windows 10" as its product's name;
/// its build number, 22000 or more, tells.
#[cfg_attr(not(windows), allow(dead_code))]
fn windows_name(product: &str, build: u32, version: Option<&str>) -> String {
    let product = if build >= 22_000 { product.replace("Windows 10", "Windows 11") } else { product.to_string() };
    match version.map(str::trim).filter(|v| !v.is_empty()) {
        Some(v) => format!("{product} ({v})"),
        None => product,
    }
}

/// An invented computer for the tests and the page's pictures: nobody's real one.
#[cfg(test)]
pub(crate) fn example() -> ThisComputer {
    let d = |kind, name: &str| Device { kind, name: name.into() };
    ThisComputer {
        system: Some("Windows 11 Home".into()),
        processor: Some("Example Core 8".into()),
        hardware: Hardware {
            memory_total_mb: Some(16 * 1024),
            memory_free_mb: Some(9 * 1024 + 410),
            pretending: false,
            cores: Some(8),
            threads: 16,
            avx2: Some(true),
            avx512: false,
            gpu: Some(hardware::Gpu { name: "Example Graphics 60".into(), integrated: false, vram_mb: Some(8 * 1024) }),
            disk_free_mb: Some(212 * 1024),
            folder: None,
        },
        drives: vec![
            Drive { place: "C:".into(), name: None, free_mb: 212 * 1024, total_mb: 931 * 1024 },
            Drive { place: "D:".into(), name: Some("Games".into()), free_mb: 71 * 1024, total_mb: 1863 * 1024 },
        ],
        screens: vec![Screen { name: Some("Example 27".into()), width: 2560, height: 1440, hz: Some(120) }, Screen { name: None, width: 1920, height: 1080, hz: Some(60) }],
        devices: vec![
            d(DeviceKind::Keyboard, "Example Keyboard"),
            d(DeviceKind::Mouse, "Example Mouse"),
            d(DeviceKind::Controller, "Wireless Controller"),
            d(DeviceKind::Microphone, "Example USB Microphone"),
            d(DeviceKind::Speaker, "Headphones"),
            d(DeviceKind::Speaker, "Speakers"),
            d(DeviceKind::Camera, "HD Webcam"),
            d(DeviceKind::Printer, "Office Printer"),
        ],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(kind: DeviceKind, name: &str, container: u128) -> Found {
        Found { kind, name: name.into(), container: Some(container), port: None }
    }

    /// ONE THING, ONE LINE: a mouse with extra buttons, a keyboard with a wheel, a controller with
    /// keys of its own and a printer that prints to a file, as a real computer lists them.
    #[test]
    fn one_thing_is_one_line() {
        use DeviceKind::*;
        let rules = Rules::load(std::path::Path::new("data"));
        let printer = |name: &str, port: &str| Found { kind: Printer, name: name.into(), container: None, port: Some(port.into()) };
        let got = tidy(
            vec![
                found(Keyboard, "Example Gaming Mouse", 1),
                found(Mouse, "Example Gaming Mouse", 1),
                found(Mouse, "Example Gaming Mouse", 1),
                found(Keyboard, "Example Keyboard", 2),
                found(Keyboard, "Example Keyboard", 2),
                found(Mouse, "Example Keyboard", 2),
                found(Controller, "Wireless Controller", 3),
                found(Keyboard, "Wireless Controller", 3),
                found(Speaker, "  ", 4),
                printer("Office Printer", "USB001"),
                printer("Microsoft Print to PDF", "PORTPROMPT:"),
                printer("Send to a note", "nul:"),
            ],
            &rules,
        );
        let want = [(Keyboard, "Example Keyboard"), (Mouse, "Example Gaming Mouse"), (Controller, "Wireless Controller"), (Printer, "Office Printer")];
        assert_eq!(got.iter().map(|d| (d.kind, d.name.as_str())).collect::<Vec<_>>(), want);
        // A mouse whose name says nothing, listed as a keyboard too, beside a real keyboard.
        let e = tidy(vec![found(Keyboard, "X7", 6), found(Mouse, "X7", 6), found(Keyboard, "Example Keyboard", 2)], &rules);
        assert_eq!(e.iter().map(|d| (d.kind, d.name.as_str())).collect::<Vec<_>>(), [(Keyboard, "Example Keyboard"), (Mouse, "X7")]);
        // A keyboard and mouse in one, and nothing else: it is both.
        let both = tidy(vec![found(Keyboard, "Keyboard and Mouse Set", 5), found(Mouse, "Keyboard and Mouse Set", 5)], &rules);
        assert_eq!(both.len(), 2, "{both:?}");
    }

    #[test]
    fn names_as_a_person_knows_them() {
        assert_eq!(plain_processor("Intel(R) Core(TM) i5-9400 CPU @ 2.90GHz"), "Intel Core i5-9400");
        assert_eq!(plain_processor("AMD Ryzen 5 5600X 6-Core Processor             "), "AMD Ryzen 5 5600X 6-Core Processor");
        assert_eq!(windows_name("Windows 10 Home", 22_631, Some("23H2")), "Windows 11 Home (23H2)");
        assert_eq!(windows_name("Windows 10 Home", 19_045, None), "Windows 10 Home");
        assert_eq!(plain_sound("Mic (3- USB Audio)"), "Mic (USB Audio)");
        assert_eq!(plain_sound("Speakers (High-Definition Audio)"), "Speakers (High-Definition Audio)");
    }

    /// THE REAL ONE (run by hand on a computer to look at: `--ignored --nocapture`).
    #[test]
    #[ignore = "reads the real computer"]
    fn this_computer_reads() {
        println!("{:#?}", read());
    }
}
