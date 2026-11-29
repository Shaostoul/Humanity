//! Whether this device is on its charger (2026-11-29, Settings > Updates, "Only while charging";
//! docs/design/platforms.md, "The rest of the approved list").
//!
//! With the setting on, a download or an install that HumanityOS starts BY ITSELF waits until the
//! device is charging (src/updater.rs `Updater::charging_allows`). A person's own Download or Install
//! goes ahead whatever this says: the setting saves battery, it never takes a choice away.
//!
//! WHO SAYS: the phone asks Android (src/updater/phone.rs `charging`, the sticky battery broadcast's
//! "plugged in"); a desktop asks its operating system here:
//! - Windows: `GetSystemPowerStatus` (its AC line and battery flags);
//! - Linux: `/sys/class/power_supply`, each supply's `type` with a mains or USB supply's `online` and
//!   a battery's `status`;
//! - macOS and anything else: not read yet, [`Power::Unknown`], and Settings says so on that computer.
//!
//! A computer that reports NO battery runs on mains power, so it always counts as charging: a
//! desktop tower never waits. Unknown counts as charging on a desktop too (the setting cannot work
//! there, and says so; waiting for an answer that never comes would stop every update), while a
//! phone's unknown counts as not charging, the way an unknown network counts as metered.

use std::path::Path;

/// What a desktop's operating system says about its power.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Power {
    /// On its charger (or a battery charging or full while plugged in).
    Charging,
    /// Running on its battery.
    OnBattery,
    /// No battery at all: mains power, always.
    NoBattery,
    /// The operating system was not asked (macOS) or did not answer.
    Unknown,
}

impl Power {
    /// Whether "Only while charging" lets a by-itself step run: anything but running on battery.
    pub fn allows(self) -> bool {
        self != Power::OnBattery
    }
}

/// This desktop's power, as its operating system says it now.
pub fn desktop() -> Power {
    #[cfg(windows)]
    {
        let mut status = windows::Win32::System::Power::SYSTEM_POWER_STATUS::default();
        // SAFETY: `status` is a plain struct of integers that the call fills in; it lives for the call.
        return match unsafe { windows::Win32::System::Power::GetSystemPowerStatus(&mut status) } {
            Ok(()) => from_windows(status.ACLineStatus, status.BatteryFlag),
            Err(e) => {
                log::warn!("Updater: Windows did not say whether this computer is charging ({e})");
                Power::Unknown
            }
        };
    }
    #[cfg(target_os = "linux")]
    {
        return from_linux(Path::new("/sys/class/power_supply"));
    }
    #[allow(unreachable_code)]
    Power::Unknown
}

/// Whether a desktop's by-itself step may run under "Only while charging" (the updater's seam).
pub fn desktop_allows() -> bool {
    desktop().allows()
}

/// Windows' answer, read: `ac` is the AC line (0 offline, 1 online, 255 unknown), `flag` the battery
/// flags (128 no system battery, 255 unknown).
pub fn from_windows(ac: u8, flag: u8) -> Power {
    if flag != 255 && flag & 128 != 0 {
        return Power::NoBattery;
    }
    match ac {
        1 => Power::Charging,
        0 => Power::OnBattery,
        _ => Power::Unknown,
    }
}

/// Linux's answer, read from a `power_supply` folder (the real one, or a test's): a mains or USB
/// supply online, or any battery charging or full, is charging; batteries and nothing online is on
/// battery; no battery at all is mains power; a folder that cannot be read is unknown. Only the
/// computer's own supplies count (`scope` absent or `System`): a wireless mouse's or a gamepad's battery
/// (`scope` `Device`) said a tower ran on battery, and a gamepad charging said a laptop on battery was
/// charging (2026-11-29, the critic).
pub fn from_linux(dir: &Path) -> Power {
    let Ok(entries) = std::fs::read_dir(dir) else { return Power::Unknown };
    let read = |p: &Path, name: &str| std::fs::read_to_string(p.join(name)).map(|s| s.trim().to_string()).unwrap_or_default();
    let (mut battery, mut plugged) = (false, false);
    for entry in entries.flatten() {
        let supply = entry.path();
        if !matches!(read(&supply, "scope").as_str(), "" | "System") {
            continue;
        }
        match read(&supply, "type").as_str() {
            "Battery" => {
                battery = true;
                if matches!(read(&supply, "status").as_str(), "Charging" | "Full") {
                    plugged = true;
                }
            }
            "Mains" | "USB" | "USB_C" | "USB_PD" => {
                if read(&supply, "online") == "1" {
                    plugged = true;
                }
            }
            _ => {}
        }
    }
    match (battery, plugged) {
        (false, _) => Power::NoBattery,
        (true, true) => Power::Charging,
        (true, false) => Power::OnBattery,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WINDOWS' ANSWER, READ: no system battery is mains power whatever the AC line says; otherwise
    /// the AC line decides, and an unknown line is unknown (never "on battery", which would stop
    /// every update on a computer that cannot tell).
    #[test]
    fn windows_power_reads_its_ac_line_and_battery_flags() {
        assert_eq!(from_windows(1, 8), Power::Charging, "online, charging");
        assert_eq!(from_windows(1, 1), Power::Charging, "online, battery high");
        assert_eq!(from_windows(0, 1), Power::OnBattery, "offline");
        assert_eq!(from_windows(255, 1), Power::Unknown);
        assert_eq!(from_windows(0, 128), Power::NoBattery, "no system battery");
        assert_eq!(from_windows(1, 128), Power::NoBattery);
        assert_eq!(from_windows(0, 255), Power::OnBattery, "an unknown battery flag is not 'no battery'");
        assert!(Power::NoBattery.allows() && Power::Charging.allows() && Power::Unknown.allows());
        assert!(!Power::OnBattery.allows());
    }

    fn supply(dir: &Path, name: &str, files: &[(&str, &str)]) {
        let d = dir.join(name);
        std::fs::create_dir_all(&d).unwrap();
        for (f, v) in files {
            std::fs::write(d.join(f), format!("{v}\n")).unwrap();
        }
    }

    /// LINUX'S ANSWER, READ from a power_supply folder: a laptop on its charger, off it, charging
    /// with no mains entry (some report only the battery), full on the charger; a desktop with no
    /// battery; a folder that is not there.
    #[test]
    fn linux_power_reads_its_supplies() {
        let on = humanity_core::test_temp::dir("power_on");
        supply(&on, "AC", &[("type", "Mains"), ("online", "1")]);
        supply(&on, "BAT0", &[("type", "Battery"), ("status", "Discharging")]);
        assert_eq!(from_linux(&on), Power::Charging, "mains online wins over a battery's word");
        let off = humanity_core::test_temp::dir("power_off");
        supply(&off, "AC", &[("type", "Mains"), ("online", "0")]);
        supply(&off, "BAT0", &[("type", "Battery"), ("status", "Discharging")]);
        assert_eq!(from_linux(&off), Power::OnBattery);
        let only_battery = humanity_core::test_temp::dir("power_bat");
        supply(&only_battery, "BAT1", &[("type", "Battery"), ("status", "Charging")]);
        assert_eq!(from_linux(&only_battery), Power::Charging);
        let full = humanity_core::test_temp::dir("power_full");
        supply(&full, "BAT0", &[("type", "Battery"), ("status", "Full")]);
        assert_eq!(from_linux(&full), Power::Charging);
        let tower = humanity_core::test_temp::dir("power_tower");
        supply(&tower, "ucsi-source-psy-1", &[("type", "USB"), ("online", "0")]);
        assert_eq!(from_linux(&tower), Power::NoBattery, "no battery: mains power");
        let gamepad_tower = humanity_core::test_temp::dir("power_gamepad");
        supply(&gamepad_tower, "hidpp_battery_0", &[("type", "Battery"), ("scope", "Device"), ("status", "Discharging")]);
        assert_eq!(from_linux(&gamepad_tower), Power::NoBattery, "a wireless mouse's battery made a tower read as on battery");
        let laptop_pad = humanity_core::test_temp::dir("power_laptop_pad");
        supply(&laptop_pad, "BAT0", &[("type", "Battery"), ("scope", "System"), ("status", "Discharging")]);
        supply(&laptop_pad, "gamepad", &[("type", "Battery"), ("scope", "Device"), ("status", "Charging")]);
        assert_eq!(from_linux(&laptop_pad), Power::OnBattery, "a gamepad charging made a laptop on battery read as charging");
        let gone = humanity_core::test_temp::path("power_gone");
        assert_eq!(from_linux(&gone), Power::Unknown);
    }
}
