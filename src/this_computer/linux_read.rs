//! Linux's own answers to what this computer is (this_computer/mod.rs), from the files the system
//! keeps about itself (/proc, /sys, /etc/os-release): read, never changed, no device opened.
//! Printers are not listed: the print service keeps its list where only an administrator may read.

use super::{DeviceKind, Drive, Found, Screen};

fn read(path: impl AsRef<std::path::Path>) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// The folders (and links) in `dir`, by name.
fn inside(dir: &str) -> Vec<std::path::PathBuf> {
    let mut out: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
    out.sort();
    out
}

pub(super) fn system() -> Option<String> {
    let text = read("/etc/os-release");
    let name = text.lines().find_map(|l| l.strip_prefix("PRETTY_NAME="))?;
    Some(name.trim_matches('"').to_string()).filter(|n| !n.is_empty())
}

pub(super) fn processor() -> Option<String> {
    let text = read("/proc/cpuinfo");
    text.lines().find_map(|l| l.split_once(':').filter(|(k, _)| matches!(k.trim(), "model name" | "Model")).map(|(_, v)| v.trim().to_string()))
}

/// The memory this computer was sold with: the pieces the system keeps it in, all of one size.
pub(super) fn memory_sold_mb() -> Option<u64> {
    const MEMORY: &str = "/sys/devices/system/memory";
    let each = u64::from_str_radix(read(format!("{MEMORY}/block_size_bytes")).trim(), 16).ok()?;
    let pieces = inside(MEMORY).iter().filter(|p| read(p.join("state")).trim() == "online").count() as u64;
    Some(pieces.saturating_mul(each) >> 20).filter(|m| *m > 0)
}

/// Every mounted disk, once each: what /proc/mounts names by a device.
pub(super) fn drives() -> Vec<Drive> {
    let mounts = read("/proc/mounts");
    let mut seen: Vec<&str> = Vec::new();
    let mut out = Vec::new();
    for line in mounts.lines() {
        let mut parts = line.split(' ');
        let (Some(device), Some(place), Some(kind)) = (parts.next(), parts.next(), parts.next()) else { continue };
        if !device.starts_with("/dev/") || device.starts_with("/dev/loop") || kind == "squashfs" || place.starts_with("/boot") || seen.contains(&device) {
            continue;
        }
        let place = place.replace("\\040", " ");
        if let Some((free_mb, total_mb)) = room(&place).filter(|(_, total)| *total > 0) {
            seen.push(device);
            out.push(Drive { system: place == "/", place, name: None, free_mb, total_mb });
        }
    }
    out
}

fn room(place: &str) -> Option<(u64, u64)> {
    let path = std::ffi::CString::new(place).ok()?;
    // SAFETY: statvfs is a plain C struct of integers, for which all zeroes is a valid value.
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    // SAFETY: a NUL-terminated path and a zeroed struct the call fills.
    if unsafe { libc::statvfs(path.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let mb = |blocks: u64| blocks.saturating_mul(s.f_frsize as u64) >> 20;
    Some((mb(s.f_bavail as u64), mb(s.f_blocks as u64)))
}

/// The screens that are connected: the name in each one's own data sheet (EDID) and the first size
/// it lists, which is its own.
pub(super) fn screens() -> Vec<Screen> {
    let connected = inside("/sys/class/drm").into_iter().filter(|p| read(p.join("status")).trim() == "connected");
    connected
        .filter_map(|p| {
            let modes = read(p.join("modes"));
            let (w, h) = modes.lines().next()?.split_once('x')?;
            let digits = |s: &str| s.chars().take_while(char::is_ascii_digit).collect::<String>().parse().ok();
            Some(Screen { name: std::fs::read(p.join("edid")).ok().and_then(|e| edid_name(&e)), width: digits(w)?, height: digits(h)?, hz: None })
        })
        .collect()
}

/// The name in a screen's data sheet: one of its four 18-byte blocks from byte 54, marked 0xFC.
fn edid_name(edid: &[u8]) -> Option<String> {
    let block = edid.get(54..126)?.chunks_exact(18).find(|b| b[0..4] == [0, 0, 0, 0xFC])?;
    let name: String = block[5..].iter().take_while(|b| **b != b'\n').map(|b| *b as char).collect();
    Some(name.trim().to_string()).filter(|n| !n.is_empty())
}

pub(super) fn devices() -> Vec<Found> {
    let mut out = input_devices(&read("/proc/bus/input/devices"));
    let one = |kind, name: String| Found { kind, name, container: None, part: 0, port: None };
    out.extend(inside("/sys/class/video4linux").iter().map(|p| one(DeviceKind::Camera, read(p.join("name")).trim().to_string())));
    // A sound card's places for sound to come out (…p) and go in (…c), under the card's own name.
    for card in inside("/proc/asound").iter().filter(|p| p.join("id").exists() && !p.is_symlink()) {
        let name = card_name(&read("/proc/asound/cards"), &card.file_name().map(|n| n.to_string_lossy().replace("card", "")).unwrap_or_default());
        let has = |end: char| std::fs::read_dir(card).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().starts_with("pcm") && e.file_name().to_string_lossy().ends_with(end));
        for (end, kind) in [('p', DeviceKind::Speaker), ('c', DeviceKind::Microphone)] {
            if let Some(n) = name.clone().filter(|_| has(end)) {
                out.push(one(kind, n));
            }
        }
    }
    out
}

/// A sound card's name from /proc/asound/cards (" 0 [PCH            ]: HDA-Intel - HDA Intel PCH").
fn card_name(cards: &str, number: &str) -> Option<String> {
    let line = cards.lines().find(|l| l.trim_start().split(' ').next() == Some(number))?;
    line.split_once(" - ").map(|(_, n)| n.trim().to_string())
}

/// The keyboards, mice and controllers in /proc/bus/input/devices: a block each, its name on the N
/// line, what it is on the H line ("kbd", "mouse0", "js0"), and its keys on the B line (a real
/// keyboard has letters: a power button is a "kbd" too). The P line says where it is plugged in and
/// which of the thing's parts it is ("usb-0000:00:14.0-2/input1"); over Bluetooth the U line tells
/// one thing from another.
fn input_devices(text: &str) -> Vec<Found> {
    let mut out = Vec::new();
    for block in text.split("\n\n") {
        let after = |start: &str| block.lines().find_map(|l| l.strip_prefix(start));
        let Some(name) = after("N: Name=").map(|n| n.trim().trim_matches('"').to_string()) else { continue };
        let handlers: Vec<&str> = after("H: Handlers=").unwrap_or_default().split_whitespace().collect();
        // The lowest 64 keys are the last word; the letters are among them.
        let letters = after("B: KEY=").and_then(|k| k.split_whitespace().last()).and_then(|w| u64::from_str_radix(w, 16).ok()).is_some_and(|w| w & 0x03FF_0000 == 0x03FF_0000);
        let kind = if handlers.iter().any(|h| h.starts_with("js")) {
            DeviceKind::Controller
        } else if handlers.iter().any(|h| h.starts_with("mouse")) {
            DeviceKind::Mouse
        } else if handlers.contains(&"kbd") && letters {
            DeviceKind::Keyboard
        } else {
            continue;
        };
        let (place, part) = after("P: Phys=").unwrap_or_default().trim().split_once("/input").unwrap_or_default();
        let thing = format!("{place} {}", after("U: Uniq=").unwrap_or_default().trim());
        let container = Some(thing.trim().to_string()).filter(|c| !c.is_empty());
        out.push(Found { kind, name, container, part: part.parse().unwrap_or(0), port: None });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // Seen red 2026-12-24 with the letters not looked at: the power button was a keyboard.
    #[test]
    fn the_input_list_reads() {
        let text = "I: Bus=0019 Vendor=0000\nN: Name=\"Power Button\"\nH: Handlers=kbd event0 \nB: KEY=10000000000000 0\n\nI: Bus=0011\nN: Name=\"Example Keyboard\"\nH: Handlers=sysrq kbd event3 leds \nB: KEY=402000000 3803078f800d001 feffffdfffefffff fffffffffffffffe\n\nI: Bus=0003\nN: Name=\"Example Mouse\"\nH: Handlers=mouse0 event4 \nB: KEY=1f0000 0 0 0 0\n\nI: Bus=0005\nN: Name=\"Wireless Controller\"\nH: Handlers=event9 js0 \n";
        let got: Vec<_> = input_devices(text).into_iter().map(|f| (f.kind, f.name)).collect();
        assert_eq!(got, vec![(DeviceKind::Keyboard, "Example Keyboard".to_string()), (DeviceKind::Mouse, "Example Mouse".to_string()), (DeviceKind::Controller, "Wireless Controller".to_string())]);
    }

    /// TWO MICE OF ONE KIND ARE TWO, by where each is plugged in, and one mouse with keys of its own
    /// is one thing with a first part.
    // Seen red 2026-12-24 with the place not kept: nothing told the two mice apart.
    #[test]
    fn where_it_is_plugged_in_tells_one_from_another() {
        let mouse = |socket: u32, part: u32, what: &str, keys: &str| format!("I: Bus=0003\nN: Name=\"Example Mouse\"\nP: Phys=usb-0000:00:14.0-{socket}/input{part}\nU: Uniq=\nH: Handlers={what} event4 \nB: KEY={keys}\n");
        let text = [mouse(1, 1, "sysrq kbd", "fffffffffffffffe"), mouse(1, 0, "mouse0", "1f0000 0 0 0 0"), mouse(2, 0, "mouse1", "1f0000 0 0 0 0")].join("\n");
        let got = input_devices(&text);
        assert_eq!(got.iter().map(|f| (f.kind, f.container.as_deref(), f.part)).collect::<Vec<_>>(), vec![(DeviceKind::Keyboard, Some("usb-0000:00:14.0-1"), 1), (DeviceKind::Mouse, Some("usb-0000:00:14.0-1"), 0), (DeviceKind::Mouse, Some("usb-0000:00:14.0-2"), 0)]);
    }

    // Seen red 2026-12-24 with the driver's name kept: "USB-Audio - Example Mic".
    #[test]
    fn a_screen_and_a_sound_card_say_their_names() {
        let mut edid = vec![0u8; 128];
        edid[72..90].copy_from_slice(b"\0\0\0\xFC\0Example 27\n  ");
        assert_eq!(edid_name(&edid).as_deref(), Some("Example 27"));
        assert_eq!(card_name(" 0 [PCH            ]: HDA-Intel - HDA Intel PCH\n                      HDA at 0x1\n 1 [Mic            ]: USB-Audio - Example Mic\n", "1").as_deref(), Some("Example Mic"));
    }
}
