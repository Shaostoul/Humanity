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
    /// Whether the system itself is on it, where a program is installed unless told otherwise.
    pub system: bool,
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
    /// The memory it was sold with. What the system may use (`hardware.memory_total_mb`) is less: a
    /// graphics part that shares it takes some first.
    pub memory_sold_mb: Option<u64>,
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
            memory_sold_mb: system_read::memory_sold_mb(),
            drives: system_read::drives(),
            screens: system_read::screens(),
            devices: tidy(system_read::devices(), &rules),
        }
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    ThisComputer { system: None, processor: None, hardware: hardware::read(), memory_sold_mb: None, drives: Vec::new(), screens: Vec::new(), devices: Vec::new() }
}

/// What the column leaves out, as `data/external/this_computer.json` holds it.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub not_printers: Vec<String>,
    /// Words in the name of one thing that is a keyboard and a mouse.
    pub two_in_one: Vec<String>,
    /// Words in the name of a game controller.
    pub controllers: Vec<String>,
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
    pub container: Option<String>,
    /// Which of that thing's parts it is; the first is what the thing is first of all.
    pub part: u32,
    /// A printer's port ("USB001", "PORTPROMPT:").
    pub port: Option<String>,
}

/// The things plugged in, each once under each kind it is, by kind and then by name:
/// - a printer that prints to no paper is left out (the rules);
/// - one thing counts once a kind: a mouse is listed several times, for its extra buttons.
///
/// A MOUSE WITH EXTRA BUTTONS IS LISTED AS A KEYBOARD TOO, a keyboard with a volume wheel as a
/// mouse, a controller as either. What a thing is first of all is what its first part is
/// ([`Found::part`]). The other kind is said too when it really is two in one (a receiver for a
/// keyboard and a mouse, by the rules' words), or when nothing else plugged in is of that kind.
/// Nothing is ever left out because of what something else is called.
pub(crate) fn tidy(found: Vec<Found>, rules: &Rules) -> Vec<Device> {
    let words = |list: &[String]| -> Vec<Regex> { list.iter().filter_map(|r| RegexBuilder::new(r).case_insensitive(true).build().ok()).collect() };
    let (not_printers, two_in_one, controllers) = (words(&rules.not_printers), words(&rules.two_in_one), words(&rules.controllers));
    let input = |k: DeviceKind| matches!(k, DeviceKind::Keyboard | DeviceKind::Mouse | DeviceKind::Controller);
    let mut kept: Vec<Found> = Vec::new();
    for f in found {
        let name = f.name.trim().to_string();
        let no_paper = f.kind == DeviceKind::Printer && not_printers.iter().any(|r| r.is_match(&name) || f.port.as_deref().is_some_and(|p| r.is_match(p)));
        if name.is_empty() || no_paper {
            continue;
        }
        let once = input(f.kind) || f.kind == DeviceKind::Camera;
        match kept.iter_mut().find(|k| once && k.kind == f.kind && k.container == f.container && (f.container.is_some() || k.name == name)) {
            // The earliest of its parts names it.
            Some(k) if f.part < k.part => (k.name, k.part) = (name, f.part),
            Some(_) => {}
            None => kept.push(Found { name, ..f }),
        }
    }
    // What the whole thing each is a part of is first of all, and whether it is two in one.
    let whole: Vec<(DeviceKind, bool)> = kept
        .iter()
        .map(|f| {
            let parts = || kept.iter().filter(|o| f.container.is_some() && input(o.kind) && o.container == f.container);
            let first = parts().min_by_key(|o| o.part).unwrap_or(f);
            if parts().any(|o| o.kind == DeviceKind::Controller) && controllers.iter().any(|r| r.is_match(&first.name)) {
                return (DeviceKind::Controller, false);
            }
            (first.kind, two_in_one.iter().any(|r| r.is_match(&first.name)))
        })
        .collect();
    let is = |i: usize| whole[i].1 || whole[i].0 == kept[i].kind;
    let shown = |i: usize| match kept[i].kind {
        // A controller's own buttons.
        DeviceKind::Keyboard | DeviceKind::Mouse if whole[i].0 == DeviceKind::Controller => false,
        DeviceKind::Keyboard | DeviceKind::Mouse => is(i) || !(0..kept.len()).any(|j| kept[j].kind == kept[i].kind && is(j)),
        _ => true,
    };
    let mut out: Vec<Device> = (0..kept.len()).filter(|i| shown(*i)).map(|i| Device { kind: kept[i].kind, name: kept[i].name.clone() }).collect();
    out.sort_by_cached_key(|d| (d.kind, d.name.to_lowercase()));
    out
}

/// Which of a thing's parts a device is, by its id on Windows: the interface and then the
/// collection it is ("HID\\VID_046D&PID_C31C&MI_01&COL02\\..."), 0 for the first or the only one.
#[cfg_attr(not(windows), allow(dead_code))]
fn part_of(id: &str) -> u32 {
    let id = id.to_uppercase();
    let after = |mark: &str| id.split_once(mark).and_then(|(_, r)| u32::from_str_radix(r.get(..2)?, 16).ok()).unwrap_or(0);
    after("&MI_") * 0x100 + after("&COL")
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
            memory_total_mb: Some(16 * 1024 - 700),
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
        memory_sold_mb: Some(16 * 1024),
        drives: vec![
            Drive { place: "C:".into(), system: true, name: None, free_mb: 212 * 1024, total_mb: 931 * 1024 },
            Drive { place: "D:".into(), system: false, name: Some("Games".into()), free_mb: 71 * 1024, total_mb: 1863 * 1024 },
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

    fn found(kind: DeviceKind, name: &str, container: u32, part: u32) -> Found {
        Found { kind, name: name.into(), container: Some(container.to_string()), part, port: None }
    }

    fn said(found: Vec<Found>) -> Vec<(DeviceKind, String)> {
        tidy(found, &Rules::load(std::path::Path::new("data"))).into_iter().map(|d| (d.kind, d.name)).collect()
    }

    /// ONE THING, ONE LINE: a mouse with extra buttons, a keyboard with a wheel, a controller with
    /// keys of its own and a printer that prints to a file, as a real computer lists them.
    // Seen red 2026-12-24 with the last part taken for the first: the mouse was the keyboard.
    #[test]
    fn one_thing_is_one_line() {
        use DeviceKind::*;
        let printer = |name: &str, port: &str| Found { kind: Printer, name: name.into(), container: None, part: 0, port: Some(port.into()) };
        let got = said(vec![
            found(Keyboard, "Example Gaming Mouse", 1, 0x101),
            found(Mouse, "Example Gaming Mouse", 1, 0),
            found(Mouse, "Example Gaming Mouse", 1, 0x103),
            found(Keyboard, "Example Keyboard", 2, 0),
            found(Keyboard, "Example Keyboard", 2, 0x104),
            found(Mouse, "Example Keyboard", 2, 0x107),
            found(Controller, "Wireless Controller", 3, 0x300),
            found(Keyboard, "Wireless Controller", 3, 0),
            found(Speaker, "  ", 4, 0),
            printer("Office Printer", "USB001"),
            printer("Microsoft Print to PDF", "PORTPROMPT:"),
            printer("Send to a note", "nul:"),
        ]);
        let want = [(Keyboard, "Example Keyboard"), (Mouse, "Example Gaming Mouse"), (Controller, "Wireless Controller"), (Printer, "Office Printer")];
        assert_eq!(got, want.map(|(k, n)| (k, n.to_string())));
    }

    /// NOTHING REAL IS LEFT OUT for what something beside it is called: a receiver for a keyboard
    /// and a mouse beside a laptop's own, and beside a security key that types; a keyboard whose keys
    /// can steer; a keyboard and mouse in one with nothing else plugged in.
    // Seen red 2026-12-24 with no thing two in one: the receiver was a mouse and no keyboard.
    #[test]
    fn nothing_real_is_left_out() {
        use DeviceKind::*;
        let own = |kind, name: &str| Found { kind, name: name.into(), container: None, part: 0, port: None };
        let both = |name: &str| vec![found(Keyboard, name, 5, 0), found(Mouse, name, 5, 0x100)];
        let count = |got: &[(DeviceKind, String)], name: &str| got.iter().filter(|(_, n)| n == name).count();
        let laptop = said([both("2.4G Keyboard Mouse"), vec![own(Keyboard, "Built-in keyboard"), own(Mouse, "Touchpad")]].concat());
        assert_eq!((laptop.len(), count(&laptop, "2.4G Keyboard Mouse")), (4, 2), "{laptop:?}");
        let receiver = said([both("USB Receiver"), vec![found(Keyboard, "Security Key", 6, 0)]].concat());
        assert_eq!((receiver.len(), count(&receiver, "USB Receiver")), (3, 2), "{receiver:?}");
        let alone = said(both("X7"));
        assert_eq!(alone.len(), 2, "{alone:?}");
        let steers = said(vec![found(Keyboard, "Example 60", 7, 0), found(Controller, "Example 60", 7, 0x100)]);
        assert_eq!(steers, [(Keyboard, "Example 60".to_string()), (Controller, "Example 60".to_string())]);
    }

    // Seen red 2026-12-24 with the interface not read: 2 where 258 was wanted.
    #[test]
    fn a_part_by_its_id() {
        let ids = [r"HID\VID_0001&PID_0002&MI_00\8&1", r"HID\VID_0001&PID_0002&MI_01&Col02\8&1", r"HID\VID_0001&PID_0002\7&1", r"ACPI\MSFT0001\4&1"];
        assert_eq!(ids.map(part_of), [0, 0x102, 0, 0]);
    }

    // Seen red 2026-12-24 with the build number not read: Windows 11 was called Windows 10.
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
